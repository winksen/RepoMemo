//! Storage for system administration: the system-administrator flag, settings
//! changed at run time, the system audit trail, and server-wide statistics.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use chrono::Utc;
use repomemo_domain::{
    CountByLabel, IndexingJobStatus, Organization, SharedUser, SharedWorkspace, SystemAuditEvent, SystemStatistics,
    SystemUser, SystemUserOrganization, SystemUserWorkspace, WorkspaceUsage,
};
use serde_json::Value;
use uuid::Uuid;

use super::{db, dialect, normalize_email, IndexingJobRow, OrganizationRow, SharedWorkspaceRow, StorageEngine};

/// What promoting the addresses listed for system administrators did.
#[derive(Debug, Clone, Default)]
pub struct AdminPromotion {
    /// Accounts that gained the role.
    pub promoted: u64,
    /// Listed addresses with no promotion on record that were not promoted: no account, an unverified one, or one made after the address was first listed.
    pub left_out: Vec<String>,
}

/// A setting a system administrator changed, as stored.
#[derive(Debug, Clone)]
pub struct StoredSystemSetting {
    pub key: String,
    pub value: Value,
    pub updated_at: String,
    pub updated_by: Option<SharedUser>,
}

/// The state checked for every authenticated request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserAccess {
    pub session_version: i64,
    /// Administers the server and acts as an administrator everywhere.
    pub is_system_admin: bool,
    /// Uses the system pages and API, without the access to every organization
    /// and workspace.
    pub is_app_admin: bool,
    /// Administers CAIRN (its models, limits and settings) without administering the server.
    pub is_cairn_admin: bool,
}

impl StorageEngine {
    /// The session version and system-administrator flag of a user, or `None`
    /// when the user no longer exists or is deactivated (so a token of a
    /// deactivated account, of either kind, is never accepted).
    pub async fn user_access(&self, user_id: &str) -> Result<Option<UserAccess>> {
        let row = self
            .db
            .read("SELECT session_version, is_system_admin, is_app_admin, is_cairn_admin FROM users WHERE id = ?1 AND deactivated_at IS NULL")
            .bind(user_id)
            .fetch_optional_as::<(i64, i64, i64, i64)>()
            .await?;
        Ok(row.map(
            |(session_version, is_system_admin, is_app_admin, is_cairn_admin)| UserAccess {
                session_version,
                is_system_admin: is_system_admin != 0,
                is_app_admin: is_app_admin != 0,
                is_cairn_admin: is_cairn_admin != 0,
            },
        ))
    }

    /// Grants or removes the CAIRN-administrator role.
    pub async fn set_cairn_admin(&self, user_id: &str, enabled: bool) -> Result<()> {
        if enabled {
            self.refuse_service_account(user_id).await?;
        }
        let changed = self
            .db
            .write("UPDATE users SET is_cairn_admin = ?1 WHERE id = ?2 AND anonymized_at IS NULL")
            .bind(enabled)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("User was not found.");
        }
        Ok(())
    }

    /// Grants or removes the app-administrator role.
    pub async fn set_app_admin(&self, user_id: &str, enabled: bool) -> Result<()> {
        if enabled {
            self.refuse_service_account(user_id).await?;
        }
        let changed = self
            .db
            .write("UPDATE users SET is_app_admin = ?1 WHERE id = ?2")
            .bind(enabled)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("User was not found.");
        }
        Ok(())
    }

    pub async fn system_admin_count(&self) -> Result<i64> {
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM users WHERE is_system_admin = 1 AND deactivated_at IS NULL")
            .scalar::<i64>()
            .await?)
    }

    /// Grants or removes the system-administrator role. The last system
    /// administrator cannot be removed, so the server always keeps one.
    pub async fn set_system_admin(&self, user_id: &str, enabled: bool) -> Result<()> {
        if enabled {
            self.refuse_service_account(user_id).await?;
        }
        let mut tx = self.db.begin().await?;
        // Take the write lock first so two concurrent removals cannot both
        // see another administrator left.
        let changed = tx
            .query("UPDATE users SET is_system_admin = ?1 WHERE id = ?2")
            .bind(enabled)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("User was not found.");
        }
        if !enabled {
            let remaining = tx
                .query("SELECT COUNT(*) FROM users WHERE is_system_admin = 1 AND deactivated_at IS NULL")
                .scalar::<i64>()
                .await?;
            if remaining == 0 {
                repomemo_domain::bail_conflict!(
                    "The last system administrator cannot be removed; grant the role to someone else first."
                );
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// Makes the accounts listed by address system administrators, once. The first start that sees an address records
    /// it; only an account that existed before that moment and has a verified address is promoted, and only once. An
    /// address registered later, or an account promoted before and demoted since, is left as it is.
    /// `left_out` names the listed addresses that were not promoted and have no promotion on record, so the start can say what to do.
    pub async fn promote_system_admins(&self, emails: &[String]) -> Result<AdminPromotion> {
        let mut report = AdminPromotion::default();
        for email in emails {
            let Ok(email) = normalize_email(email) else {
                continue;
            };
            let now = Utc::now().to_rfc3339();
            self.db
                .write(
                    "INSERT INTO system_admin_promotions (email, first_seen_at) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                )
                .bind(&email)
                .bind(&now)
                .execute()
                .await?;
            let (first_seen_at, promoted_at): (String, Option<String>) = self
                .db
                .write("SELECT first_seen_at, promoted_at FROM system_admin_promotions WHERE email = ?1")
                .bind(&email)
                .fetch_one_as()
                .await?;
            if promoted_at.is_some() {
                continue;
            }
            let account: Option<(String, i64)> = self.db.write(
                "SELECT id, is_system_admin FROM users WHERE email = ?1 AND email_unverified_at IS NULL AND created_at < ?2",
            )
            .bind(&email)
            .bind(&first_seen_at)
            .fetch_optional_as()
            .await?;
            let Some((user_id, is_admin)) = account else {
                report.left_out.push(email);
                continue;
            };
            if is_admin == 0 {
                report.promoted += self
                    .db
                    .write("UPDATE users SET is_system_admin = 1 WHERE id = ?1")
                    .bind(&user_id)
                    .execute()
                    .await?;
            }
            self.db
                .write("UPDATE system_admin_promotions SET user_id = ?1, promoted_at = ?2 WHERE email = ?3")
                .bind(&user_id)
                .bind(&now)
                .bind(&email)
                .execute()
                .await?;
        }
        Ok(report)
    }

    pub async fn organization_exists(&self, organization_id: &str) -> Result<bool> {
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM organizations WHERE id = ?1")
            .bind(organization_id)
            .scalar::<i64>()
            .await?
            > 0)
    }

    /// Every organization, with the role a system administrator holds in it:
    /// owner where they own it, administrator everywhere else.
    pub async fn list_organizations_for_system_admin(&self, user_id: &str) -> Result<Vec<Organization>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT o.id, o.name,
                   CASE m.role WHEN 'owner' THEN 'owner' ELSE 'admin' END AS role,
                   o.created_at, o.updated_at, o.description, o.icon, CAST(0 AS BIGINT) AS guest
            FROM organizations o
            LEFT JOIN organization_memberships m ON m.organization_id = o.id AND m.user_id = ?1
            ORDER BY o.name ASC, o.id
            "#,
            )
            .bind(user_id)
            .fetch_all_as::<OrganizationRow>()
            .await?;
        Ok(rows.into_iter().map(Organization::from).collect())
    }

    /// Every workspace, with the role a system administrator holds in it.
    pub async fn list_shared_workspaces_for_system_admin(&self, user_id: &str) -> Result<Vec<SharedWorkspace>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT w.id, w.name, w.created_at, w.updated_at, w.settings_json, wo.organization_id,
                   CASE wm.role WHEN 'owner' THEN 'owner' ELSE 'admin' END AS role
            FROM workspaces w
            INNER JOIN workspace_organizations wo ON wo.workspace_id = w.id
            LEFT JOIN workspace_memberships wm ON wm.workspace_id = w.id AND wm.user_id = ?1
            ORDER BY w.updated_at DESC, w.name ASC, w.id
            "#,
            )
            .bind(user_id)
            .fetch_all_as::<SharedWorkspaceRow>()
            .await?;
        rows.into_iter().map(SharedWorkspace::try_from).collect()
    }

    pub async fn list_system_users(&self) -> Result<Vec<SystemUser>> {
        let backend = self.db.backend();
        let by_person = dialect::ci(backend, "u.display_name");
        let now = Utc::now().to_rfc3339();
        let rows = self.db.read(
            format!(r#"
            SELECT u.id, u.email, u.display_name, u.created_at, u.last_connected_at, u.is_system_admin, u.is_app_admin, u.is_cairn_admin,
              u.deactivated_at, u.anonymized_at,
              (SELECT COUNT(*) FROM organization_memberships m WHERE m.user_id = u.id) AS organization_count,
              (SELECT COUNT(*) FROM workspace_memberships m WHERE m.user_id = u.id) AS workspace_count,
              (SELECT COUNT(*) FROM refresh_tokens t WHERE t.user_id = u.id AND t.revoked_at IS NULL AND t.expires_at > ?1) AS active_sessions,
              (SELECT COUNT(*) FROM user_mfa f WHERE f.user_id = u.id AND f.enabled = 1) AS two_step
            FROM users u
            ORDER BY (u.deactivated_at IS NOT NULL) ASC, u.is_system_admin DESC, u.is_app_admin DESC, u.is_cairn_admin DESC, {by_person}, u.id
            "#),
        )
        .bind(&now)
        .fetch_all()
        .await?;
        let memberships = self.db.read(
            format!("SELECT m.user_id, m.workspace_id, w.name, m.role, o.id AS organization_id, o.name AS organization_name FROM workspace_memberships m JOIN workspaces w ON w.id = m.workspace_id LEFT JOIN workspace_organizations wo ON wo.workspace_id = w.id LEFT JOIN organizations o ON o.id = wo.organization_id ORDER BY {}, w.id", dialect::ci(backend, "w.name")),
        )
        .fetch_all()
        .await?;
        let mut workspaces_by_user: BTreeMap<String, Vec<SystemUserWorkspace>> = BTreeMap::new();
        for row in memberships {
            workspaces_by_user
                .entry(row.get("user_id")?)
                .or_default()
                .push(SystemUserWorkspace {
                    workspace_id: row.get("workspace_id")?,
                    name: row.get("name")?,
                    role: row.get("role")?,
                    organization_id: row.get("organization_id")?,
                    organization_name: row.get("organization_name")?,
                });
        }
        let organization_memberships = self.db.read(
            format!("SELECT m.user_id, o.id AS organization_id, o.name, m.role FROM organization_memberships m JOIN organizations o ON o.id = m.organization_id ORDER BY {}, o.id", dialect::ci(backend, "o.name")),
        )
        .fetch_all()
        .await?;
        let mut organizations_by_user: BTreeMap<String, Vec<SystemUserOrganization>> = BTreeMap::new();
        for row in organization_memberships {
            organizations_by_user
                .entry(row.get("user_id")?)
                .or_default()
                .push(SystemUserOrganization {
                    organization_id: row.get("organization_id")?,
                    name: row.get("name")?,
                    role: row.get("role")?,
                });
        }
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(SystemUser {
                    id: row.get("id")?,
                    email: row.get("email")?,
                    display_name: row.get("display_name")?,
                    created_at: row.get("created_at")?,
                    last_connected_at: row.get("last_connected_at")?,
                    is_system_admin: row.get::<i64>("is_system_admin")? != 0,
                    is_app_admin: row.get::<i64>("is_app_admin")? != 0,
                    is_cairn_admin: row.get::<i64>("is_cairn_admin")? != 0,
                    deactivated_at: row.get("deactivated_at")?,
                    anonymized_at: row.get("anonymized_at")?,
                    organization_count: row.get("organization_count")?,
                    workspace_count: row.get("workspace_count")?,
                    active_sessions: row.get("active_sessions")?,
                    two_step: row.get::<i64>("two_step")? != 0,
                    workspaces: workspaces_by_user
                        .remove(row.get::<String>("id")?.as_str())
                        .unwrap_or_default(),
                    organizations: organizations_by_user
                        .remove(row.get::<String>("id")?.as_str())
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    pub async fn system_statistics(&self) -> Result<SystemStatistics> {
        let now = Utc::now();
        let since = |days: i64| (now - chrono::Duration::days(days)).to_rfc3339();
        let count = |sql: &'static str| async move { self.db.read(sql).scalar::<i64>().await };
        let active_since = |cutoff: String| async move {
            self.db
                .read("SELECT COUNT(*) FROM users WHERE last_connected_at >= ?1")
                .bind(cutoff)
                .scalar::<i64>()
                .await
        };
        let jobs_by_status = self
            .db
            .read("SELECT status, COUNT(*) FROM indexing_jobs GROUP BY status ORDER BY status")
            .fetch_all_as::<(String, i64)>()
            .await?
            .into_iter()
            .map(|(label, count)| CountByLabel { label, count })
            .collect();
        Ok(SystemStatistics {
            user_count: count("SELECT COUNT(*) FROM users").await?,
            system_admin_count: count("SELECT COUNT(*) FROM users WHERE is_system_admin = 1").await?,
            users_active_last_7_days: active_since(since(7)).await?,
            users_active_last_30_days: active_since(since(30)).await?,
            active_session_count: self.db.read(
                "SELECT COUNT(*) FROM refresh_tokens WHERE revoked_at IS NULL AND expires_at > ?1",
            )
            .bind(now.to_rfc3339())
            .scalar::<i64>()
            .await?,
            organization_count: count("SELECT COUNT(*) FROM organizations").await?,
            workspace_count: count("SELECT COUNT(*) FROM workspaces").await?,
            artifact_count: count("SELECT COUNT(*) FROM artifacts").await?,
            artifact_bytes: count("SELECT CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) FROM artifacts").await?,
            indexed_artifact_count: count("SELECT COUNT(*) FROM artifacts WHERE indexed_at IS NOT NULL").await?,
            blob_count: count("SELECT COUNT(*) FROM blobs").await?,
            blob_bytes: count("SELECT CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) FROM blobs").await?,
            chunk_count: count("SELECT COUNT(*) FROM chunks").await?,
            embedding_count: count("SELECT COUNT(*) FROM chunk_embeddings").await?,
            memory_card_count: count("SELECT COUNT(*) FROM memory_cards").await?,
            task_count: count("SELECT COUNT(*) FROM workspace_tasks").await?,
            comment_count: count("SELECT COUNT(*) FROM artifact_comments").await?,
            repository_count: self
                .db
                .read(format!(
                    "SELECT COUNT(*) FROM sources WHERE type = 'git_repo' AND NOT {}",
                    super::repo::is_linked_folder(self.db.backend())
                ))
                .scalar::<i64>()
                .await?,
            linked_folder_count: self
                .db
                .read(format!(
                    "SELECT COUNT(*) FROM sources WHERE type = 'git_repo' AND {}",
                    super::repo::is_linked_folder(self.db.backend())
                ))
                .scalar::<i64>()
                .await?,
            enabled_provider_count: count("SELECT COUNT(*) FROM provider_settings WHERE enabled = 1").await?,
            cloud_provider_count: self
                .db
                .read(format!(
                    "SELECT COUNT(*) FROM provider_settings WHERE enabled = 1 AND (provider_type = 'openrouter' OR (provider_type = 'openai_compatible' AND CAST({} AS TEXT) IN ('1', 'true')))",
                    dialect::json_text(self.db.backend(), "metadata_json", "$.cloud_content_acknowledged")
                ))
                .scalar()
                .await?,
            jobs_by_status,
        })
    }

    /// Activity per day across every workspace since `since` (RFC 3339).
    pub async fn system_activity_by_day(&self, since: &str) -> Result<Vec<CountByLabel>> {
        Ok(self.db.read(
            "SELECT substr(created_at, 1, 10) AS day, COUNT(*) FROM workspace_activity WHERE created_at >= ?1 GROUP BY day ORDER BY day",
        )
        .bind(since)
        .fetch_all_as::<(String, i64)>()
        .await?
        .into_iter()
        .map(|(label, count)| CountByLabel { label, count })
        .collect())
    }

    /// Activity per action across every workspace since `since`, most
    /// frequent first.
    pub async fn system_activity_by_action(&self, since: &str) -> Result<Vec<CountByLabel>> {
        Ok(self.db.read(
            "SELECT action, COUNT(*) AS total FROM workspace_activity WHERE created_at >= ?1 GROUP BY action ORDER BY total DESC, action",
        )
        .bind(since)
        .fetch_all_as::<(String, i64)>()
        .await?
        .into_iter()
        .map(|(label, count)| CountByLabel { label, count })
        .collect())
    }

    /// The most active people since `since`, by recorded activity.
    pub async fn system_top_users(&self, since: &str, limit: i64) -> Result<Vec<CountByLabel>> {
        Ok(self
            .db
            .read(
                r#"
            SELECT u.display_name || ' <' || u.email || '>' AS label, COUNT(*) AS total
            FROM workspace_activity a INNER JOIN users u ON u.id = a.actor_user_id
            WHERE a.created_at >= ?1
            GROUP BY u.id ORDER BY total DESC, u.id LIMIT ?2
            "#,
            )
            .bind(since)
            .bind(limit.clamp(1, 100))
            .fetch_all_as::<(String, i64)>()
            .await?
            .into_iter()
            .map(|(label, count)| CountByLabel { label, count })
            .collect())
    }

    /// Each workspace's footprint and recent use, largest first.
    pub async fn system_workspace_usage(&self, since: &str) -> Result<Vec<WorkspaceUsage>> {
        let rows = self.db.read(
            r#"
            SELECT w.id, w.name, o.id AS organization_id, o.name AS organization_name,
              (SELECT COUNT(*) FROM workspace_memberships m WHERE m.workspace_id = w.id) AS member_count,
              (SELECT COUNT(*) FROM artifacts a WHERE a.workspace_id = w.id) AS artifact_count,
              (SELECT CAST(COALESCE(SUM(a.size_bytes), 0) AS BIGINT) FROM artifacts a WHERE a.workspace_id = w.id) AS artifact_bytes,
              (SELECT COUNT(*) FROM chunks c WHERE c.workspace_id = w.id) AS chunk_count,
              (SELECT COUNT(*) FROM workspace_activity e WHERE e.workspace_id = w.id AND e.created_at >= ?1) AS activity_count,
              (SELECT COUNT(*) FROM workspace_activity e WHERE e.workspace_id = w.id AND e.created_at >= ?1 AND e.action IN ('ai_question_answered', 'ai_overview_generated', 'repository_summarized', 'assistant_answered')) AS ai_count,
              (SELECT MAX(e.created_at) FROM workspace_activity e WHERE e.workspace_id = w.id) AS last_activity_at
            FROM workspaces w
            LEFT JOIN workspace_organizations wo ON wo.workspace_id = w.id
            LEFT JOIN organizations o ON o.id = wo.organization_id
            ORDER BY artifact_bytes DESC, w.name ASC, w.id
            "#,
        )
        .bind(since)
        .fetch_all()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(WorkspaceUsage {
                    workspace_id: row.get("id")?,
                    workspace_name: row.get("name")?,
                    organization_id: row.get("organization_id")?,
                    organization_name: row.get("organization_name")?,
                    member_count: row.get("member_count")?,
                    artifact_count: row.get("artifact_count")?,
                    artifact_bytes: row.get("artifact_bytes")?,
                    chunk_count: row.get("chunk_count")?,
                    activity_last_30_days: row.get("activity_count")?,
                    ai_requests_last_30_days: row.get("ai_count")?,
                    last_activity_at: row.get("last_activity_at")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// Recent jobs across every workspace, newest first.
    pub async fn list_all_jobs(&self, status: Option<&str>, limit: i64) -> Result<Vec<IndexingJobStatus>> {
        let mut builder = db::Statement::new(
            "SELECT id, workspace_id, source_id, kind, status, stage, progress_current, progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id FROM indexing_jobs",
        );
        if let Some(status) = status {
            builder.push(" WHERE status = ").push_bind(status.to_owned());
        }
        builder.push(" ORDER BY created_at DESC, id DESC LIMIT ");
        builder.push_bind(limit.clamp(1, 500));
        Ok(self
            .db
            .read_statement(builder)
            .fetch_all_as::<IndexingJobRow>()
            .await?
            .into_iter()
            .map(IndexingJobStatus::from)
            .collect())
    }

    pub async fn list_all_jobs_page(
        &self,
        status: Option<&str>,
        after_id: Option<&str>,
        limit: i64,
    ) -> Result<(Vec<IndexingJobStatus>, i64)> {
        let mut builder = db::Statement::new(
            "SELECT id, workspace_id, source_id, kind, status, stage, progress_current, progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id FROM indexing_jobs WHERE 1=1",
        );
        if let Some(status) = status {
            builder.push(" AND status = ").push_bind(status.to_owned());
        }
        if let Some(after_id) = after_id {
            builder
                .push(" AND EXISTS (SELECT 1 FROM indexing_jobs page_end WHERE page_end.id = ")
                .push_bind(after_id.to_owned());
            builder.push(" AND (indexing_jobs.created_at < page_end.created_at OR (indexing_jobs.created_at = page_end.created_at AND indexing_jobs.id < page_end.id)))");
        }
        builder
            .push(" ORDER BY created_at DESC, id DESC LIMIT ")
            .push_bind(limit.clamp(1, 101));
        let rows = self.db.read_statement(builder).fetch_all_as::<IndexingJobRow>().await?;
        let total = if let Some(status) = status {
            self.db
                .read("SELECT COUNT(*) FROM indexing_jobs WHERE status = ?1")
                .bind(status)
                .scalar::<i64>()
                .await?
        } else {
            self.db
                .read("SELECT COUNT(*) FROM indexing_jobs")
                .scalar::<i64>()
                .await?
        };
        Ok((rows.into_iter().map(IndexingJobStatus::from).collect(), total))
    }

    /// Workspace names by id, to label jobs and usage rows.
    pub async fn workspace_names(&self) -> Result<BTreeMap<String, String>> {
        Ok(self
            .db
            .read("SELECT id, name FROM workspaces")
            .fetch_all_as::<(String, String)>()
            .await?
            .into_iter()
            .collect())
    }

    pub async fn list_system_settings(&self) -> Result<Vec<StoredSystemSetting>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT s.key, s.value_json, s.updated_at, u.id AS user_id, u.email AS user_email, u.display_name AS user_name
            FROM system_settings s LEFT JOIN users u ON u.id = s.updated_by_user_id
            ORDER BY s.key
            "#,
            )
            .fetch_all()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(StoredSystemSetting {
                    key: row.get("key")?,
                    value: serde_json::from_str(&row.get::<String>("value_json")?).unwrap_or(Value::Null),
                    updated_at: row.get("updated_at")?,
                    updated_by: row.person("user")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    pub async fn set_system_setting(&self, key: &str, value: &Value, actor_user_id: Option<&str>) -> Result<()> {
        self.db
            .write(
                r#"
            INSERT INTO system_settings (key, value_json, updated_at, updated_by_user_id)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json,
              updated_at = excluded.updated_at, updated_by_user_id = excluded.updated_by_user_id
            "#,
            )
            .bind(key)
            .bind(serde_json::to_string(value)?)
            .bind(Utc::now().to_rfc3339())
            .bind(actor_user_id)
            .execute()
            .await?;
        Ok(())
    }

    /// Removes a run-time setting so the environment default applies again.
    pub async fn delete_system_setting(&self, key: &str) -> Result<bool> {
        Ok(self
            .db
            .write("DELETE FROM system_settings WHERE key = ?1")
            .bind(key)
            .execute()
            .await?
            > 0)
    }

    pub async fn record_system_event(&self, actor_user_id: Option<&str>, action: &str, detail: &str) -> Result<()> {
        self.db.write(
            "INSERT INTO system_audit_events (id, created_at, actor_user_id, action, detail) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(Utc::now().to_rfc3339())
        .bind(actor_user_id)
        .bind(action)
        .bind(detail)
        .execute()
        .await
        .context("the system audit event could not be recorded")?;
        // Sealed at once, with whatever other writers added (V0.11.38).
        self.seal_audit_events().await?;
        Ok(())
    }

    pub async fn list_system_events(&self, limit: i64) -> Result<Vec<SystemAuditEvent>> {
        let newest = match self.db.backend() {
            dialect::Backend::Sqlite => "e.rowid",
            dialect::Backend::Postgres => "e.id",
        };
        let rows = self
            .db
            .read(format!(
                r#"
            SELECT e.id, e.created_at, e.action, e.detail, e.prev_hash, e.hash, u.id AS user_id, u.email AS user_email, u.display_name AS user_name
            FROM system_audit_events e LEFT JOIN users u ON u.id = e.actor_user_id
            ORDER BY e.created_at DESC, {newest} DESC LIMIT ?1
            "#
            ))
            .bind(limit.clamp(1, 1000))
            .fetch_all()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(SystemAuditEvent {
                    id: row.get("id")?,
                    created_at: row.get("created_at")?,
                    action: row.get("action")?,
                    detail: row.get("detail")?,
                    prev_hash: row.get("prev_hash")?,
                    hash: row.get("hash")?,
                    actor: row.person("user")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// A page of audit events, oldest first, for an export: those recorded
    /// from `from` (inclusive) until `until` (exclusive), as RFC 3339 times, after
    /// the event at `after` (its time and id) when the previous page ended there.
    pub async fn list_system_events_page(
        &self,
        from: Option<&str>,
        until: Option<&str>,
        after: Option<(&str, &str)>,
        limit: i64,
    ) -> Result<Vec<SystemAuditEvent>> {
        self.list_system_events_scoped(from, until, after, limit, false).await
    }

    /// The same page, optionally only the identity events: provider configuration, linking, sign-in, enforcement,
    /// break-glass use, group mapping and provider logout.
    pub async fn list_system_events_scoped(
        &self,
        from: Option<&str>,
        until: Option<&str>,
        after: Option<(&str, &str)>,
        limit: i64,
        identity_only: bool,
    ) -> Result<Vec<SystemAuditEvent>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT e.id, e.created_at, e.action, e.detail, e.prev_hash, e.hash, u.id AS user_id, u.email AS user_email, u.display_name AS user_name
            FROM system_audit_events e LEFT JOIN users u ON u.id = e.actor_user_id
            WHERE (CAST(?1 AS TEXT) IS NULL OR e.created_at >= ?1)
              AND (CAST(?2 AS TEXT) IS NULL OR e.created_at < ?2)
              AND (CAST(?3 AS TEXT) IS NULL OR e.created_at > ?3 OR (e.created_at = ?3 AND e.id > ?4))
              AND (?6 = 0 OR e.action LIKE 'identity\_%' ESCAPE '\' OR e.action = 'break_glass_sign_in')
            ORDER BY e.created_at ASC, e.id ASC LIMIT ?5
            "#,
            )
            .bind(from)
            .bind(until)
            .bind(after.map(|(at, _)| at))
            .bind(after.map(|(_, id)| id))
            .bind(limit.clamp(1, 5000))
            .bind(i64::from(identity_only))
            .fetch_all()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(SystemAuditEvent {
                    id: row.get("id")?,
                    created_at: row.get("created_at")?,
                    action: row.get("action")?,
                    detail: row.get("detail")?,
                    prev_hash: row.get("prev_hash")?,
                    hash: row.get("hash")?,
                    actor: row.person("user")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// How many audit events fall in the same range.
    pub async fn count_system_events(&self, from: Option<&str>, until: Option<&str>) -> Result<i64> {
        self.count_system_events_scoped(from, until, false).await
    }

    pub async fn count_system_events_scoped(
        &self,
        from: Option<&str>,
        until: Option<&str>,
        identity_only: bool,
    ) -> Result<i64> {
        Ok(self.db.read(
            "SELECT COUNT(*) FROM system_audit_events e WHERE (CAST(?1 AS TEXT) IS NULL OR e.created_at >= ?1) AND (CAST(?2 AS TEXT) IS NULL OR e.created_at < ?2) AND (?3 = 0 OR e.action LIKE 'identity\\_%' ESCAPE '\\' OR e.action = 'break_glass_sign_in')",
        )
        .bind(from)
        .bind(until)
        .bind(i64::from(identity_only))
        .scalar::<i64>()
        .await?)
    }

    /// Deletes system audit events recorded before `cutoff`.
    pub async fn prune_system_events(&self, cutoff: &str) -> Result<u64> {
        Ok(self
            .db
            .write("DELETE FROM system_audit_events WHERE created_at < ?1")
            .bind(cutoff)
            .execute()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use crate::{StorageConfig, StorageEngine};
    use serde_json::json;

    /// Every event of a range, read the way an export reads them: pages of a thousand.
    async fn read_pages(
        storage: &StorageEngine,
        from: Option<&str>,
        until: Option<&str>,
    ) -> Vec<repomemo_domain::SystemAuditEvent> {
        let mut seen = Vec::new();
        let mut after: Option<(String, String)> = None;
        loop {
            let page = storage
                .list_system_events_page(
                    from,
                    until,
                    after.as_ref().map(|(at, id)| (at.as_str(), id.as_str())),
                    1000,
                )
                .await
                .unwrap();
            let Some(last) = page.last() else { break };
            after = Some((last.created_at.clone(), last.id.clone()));
            let full = page.len() == 1000;
            seen.extend(page);
            if !full {
                break;
            }
        }
        seen
    }

    #[tokio::test]
    async fn the_identity_scope_exports_only_provider_and_sign_in_events() {
        let dir = std::env::temp_dir().join(format!("repomemo-audit-scope-{}", uuid::Uuid::new_v4()));
        let storage = StorageEngine::open(StorageConfig::new(dir)).await.unwrap();
        for action in [
            "identity_linked",
            "audit_exported",
            "break_glass_sign_in",
            "identity_sign_in_failed",
            "identityXsign_in",
            "password_reset_used",
        ] {
            storage
                .record_system_event(None, action, "fixed sentence")
                .await
                .unwrap();
        }
        let all = storage
            .list_system_events_scoped(None, None, None, 100, false)
            .await
            .unwrap();
        let identity = storage
            .list_system_events_scoped(None, None, None, 100, true)
            .await
            .unwrap();
        assert_eq!(all.len(), 6);
        let mut actions: Vec<_> = identity.iter().map(|e| e.action.as_str()).collect();
        actions.sort_unstable();
        assert_eq!(
            actions,
            ["break_glass_sign_in", "identity_linked", "identity_sign_in_failed"]
        );
        assert_eq!(storage.count_system_events_scoped(None, None, true).await.unwrap(), 3);
        assert_eq!(storage.count_system_events_scoped(None, None, false).await.unwrap(), 6);
    }
    #[tokio::test]
    async fn the_audit_trail_is_read_in_pages_oldest_first_within_a_range() {
        let data_dir = std::env::temp_dir().join(format!("repomemo-audit-pages-{}", uuid::Uuid::new_v4()));
        let storage = StorageEngine::open(StorageConfig::new(data_dir.clone())).await.unwrap();
        for index in 0..2_300 {
            storage
                .record_system_event(None, "test", &format!("Event {index}"))
                .await
                .unwrap();
        }
        let everything = read_pages(&storage, None, None).await;
        assert_eq!(everything.len(), 2_300);
        assert_eq!(storage.count_system_events(None, None).await.unwrap(), 2_300);
        let ids = everything
            .iter()
            .map(|event| event.id.clone())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(ids.len(), 2_300, "no event is read twice");
        assert!(
            everything
                .windows(2)
                .all(|pair| (&pair[0].created_at, &pair[0].id) <= (&pair[1].created_at, &pair[1].id)),
            "oldest first"
        );

        // A range keeps its start and leaves its end out.
        let middle = &everything[1_000];
        let from_middle = read_pages(&storage, Some(&middle.created_at), None).await;
        assert_eq!(from_middle.first().unwrap().id, middle.id, "the start is included");
        assert_eq!(
            storage
                .count_system_events(Some(&middle.created_at), None)
                .await
                .unwrap() as usize,
            from_middle.len()
        );
        let before_middle = read_pages(&storage, None, Some(&middle.created_at)).await;
        assert!(
            before_middle.iter().all(|event| event.created_at < middle.created_at),
            "the end is left out"
        );
        assert_eq!(before_middle.len() + from_middle.len(), 2_300);
        assert!(read_pages(&storage, Some("2999-01-01T00:00:00+00:00"), None)
            .await
            .is_empty());
        storage.close().await;
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn system_admins_see_everything_and_the_last_one_stays() {
        let data_dir = std::env::temp_dir().join(format!("repomemo-system-{}", uuid::Uuid::new_v4()));
        let storage = StorageEngine::open(StorageConfig::new(data_dir.clone())).await.unwrap();
        let owner = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
        let admin = storage.create_user("Admin@Example.com", "Admin", "hash").await.unwrap();
        let organization = storage.create_organization(&owner.id, "Team").await.unwrap();
        storage
            .create_shared_workspace(&owner.id, &organization.id, "Ledger")
            .await
            .unwrap();

        assert!(storage.list_organizations_for_user(&admin.id).await.unwrap().is_empty());
        assert_eq!(
            storage
                .promote_system_admins(&["admin@example.com".to_owned(), "nobody@example.com".to_owned()])
                .await
                .unwrap()
                .promoted,
            1
        );
        // A second start promotes nothing again, and an address registered after it was first listed is never promoted.
        let later = storage
            .create_user("nobody@example.com", "Later", "hash")
            .await
            .unwrap();
        let again = storage
            .promote_system_admins(&["admin@example.com".to_owned(), "nobody@example.com".to_owned()])
            .await
            .unwrap();
        assert_eq!(again.promoted, 0);
        assert_eq!(again.left_out, vec!["nobody@example.com".to_owned()]);
        assert!(!storage.user_access(&later.id).await.unwrap().unwrap().is_system_admin);
        let access = storage.user_access(&admin.id).await.unwrap().unwrap();
        assert!(access.is_system_admin);

        let organizations = storage.list_organizations_for_system_admin(&admin.id).await.unwrap();
        assert_eq!(organizations.len(), 1);
        assert_eq!(organizations[0].role, repomemo_domain::OrganizationRole::Admin);
        let workspaces = storage
            .list_shared_workspaces_for_system_admin(&admin.id)
            .await
            .unwrap();
        assert_eq!(workspaces.len(), 1);
        assert!(matches!(workspaces[0].role, repomemo_domain::WorkspaceRole::Admin));
        let owned = storage
            .list_shared_workspaces_for_system_admin(&owner.id)
            .await
            .unwrap();
        assert!(
            matches!(owned[0].role, repomemo_domain::WorkspaceRole::Owner),
            "owners stay owners"
        );

        assert!(
            storage.set_system_admin(&admin.id, false).await.is_err(),
            "the last one stays"
        );
        storage.set_system_admin(&owner.id, true).await.unwrap();
        storage.set_system_admin(&admin.id, false).await.unwrap();
        assert_eq!(storage.system_admin_count().await.unwrap(), 1);

        let users = storage.list_system_users().await.unwrap();
        assert_eq!(users.len(), 3);
        assert!(users[0].is_system_admin);
        let statistics = storage.system_statistics().await.unwrap();
        assert_eq!(
            (
                statistics.user_count,
                statistics.organization_count,
                statistics.workspace_count
            ),
            (3, 1, 1)
        );
        let usage = storage.system_workspace_usage("1970-01-01T00:00:00Z").await.unwrap();
        assert_eq!(usage[0].member_count, 1);
        assert_eq!(usage[0].activity_last_30_days, 1, "workspace creation is recorded");

        storage
            .set_system_setting("allow_registration", &json!(false), Some(&owner.id))
            .await
            .unwrap();
        let settings = storage.list_system_settings().await.unwrap();
        assert_eq!(settings[0].value, json!(false));
        assert_eq!(settings[0].updated_by.as_ref().unwrap().id, owner.id);
        assert!(storage.delete_system_setting("allow_registration").await.unwrap());
        assert!(storage.list_system_settings().await.unwrap().is_empty());

        storage
            .record_system_event(Some(&owner.id), "test", "Something happened.")
            .await
            .unwrap();
        let events = storage.list_system_events(10).await.unwrap();
        assert_eq!(events[0].actor.as_ref().unwrap().display_name, "Owner");

        drop(storage);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}
