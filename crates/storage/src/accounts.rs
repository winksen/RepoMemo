//! The life of an account: deactivation and reactivation (roadmap F15a,
//! V0.2.16). A deactivated account keeps everything it wrote and every
//! membership, but cannot sign in or use a token.

use super::*;

/// An organization or workspace an account owns, which stands in the way of
/// deactivating it until the ownership is transferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedPlace {
    /// `organization` or `workspace`.
    pub kind: &'static str,
    pub id: String,
    pub name: String,
}

/// What anonymizing an account removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Anonymization {
    pub memberships: u64,
    pub notifications: u64,
    pub conversations: u64,
    pub summaries_rewritten: u64,
}

/// The name an anonymized account shows wherever what it wrote is credited.
pub const FORMER_MEMBER: &str = "Former member";

/// What deactivating an account ended.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deactivation {
    pub personal_tokens: u64,
    pub invitations: u64,
}

impl StorageEngine {
    /// Whether the account is deactivated. An unknown account is not.
    pub async fn is_deactivated(&self, user_id: &str) -> Result<bool> {
        let at = self
            .db
            .read("SELECT deactivated_at FROM users WHERE id = ?1")
            .bind(user_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten();
        Ok(at.is_some())
    }

    /// The organizations and workspaces the account owns, by name.
    pub async fn owned_places(&self, user_id: &str) -> Result<Vec<OwnedPlace>> {
        // The union sits in a sub-query: PostgreSQL orders a union by its column names only, not by an expression.
        let order = dialect::ci(self.db.backend(), "name");
        let rows = self
            .db
            .read(format!(
                r#"SELECT kind, id, name FROM (
                     SELECT 'organization' AS kind, o.id AS id, o.name AS name
                     FROM organization_memberships m JOIN organizations o ON o.id = m.organization_id
                     WHERE m.user_id = ?1 AND m.role = 'owner'
                     UNION ALL
                     SELECT 'workspace', w.id, w.name
                     FROM workspace_memberships m JOIN workspaces w ON w.id = m.workspace_id
                     WHERE m.user_id = ?1 AND m.role = 'owner'
                   ) places ORDER BY {order} ASC, kind ASC"#
            ))
            .bind(user_id)
            .fetch_all()
            .await?;
        rows.into_iter()
            .map(|row| {
                let kind: String = row.get(0)?;
                Ok(OwnedPlace {
                    kind: if kind == "organization" {
                        "organization"
                    } else {
                        "workspace"
                    },
                    id: row.get(1)?,
                    name: row.get(2)?,
                })
            })
            .collect()
    }

    /// Deactivates an account in one step: it can no longer sign in, its
    /// sessions, tokens, pending links and the invitations it sent end, and
    /// every access token already issued stops working. Returns `None` when
    /// the account was already deactivated.
    ///
    /// The server always keeps an active system administrator.
    pub async fn deactivate_user(&self, user_id: &str) -> Result<Option<Deactivation>> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let changed = tx
            .query("UPDATE users SET deactivated_at = ?1, session_version = session_version + 1, updated_at = ?1 WHERE id = ?2 AND deactivated_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            let exists: i64 = tx
                .query("SELECT COUNT(*) FROM users WHERE id = ?1")
                .bind(user_id)
                .scalar()
                .await?;
            if exists == 0 {
                repomemo_domain::bail_not_found!("User was not found.");
            }
            return Ok(None);
        }
        let remaining: i64 = tx
            .query("SELECT COUNT(*) FROM users WHERE is_system_admin = 1 AND deactivated_at IS NULL")
            .scalar()
            .await?;
        let was_admin: i64 = tx
            .query("SELECT is_system_admin FROM users WHERE id = ?1")
            .bind(user_id)
            .scalar()
            .await?;
        if was_admin != 0 && remaining == 0 {
            repomemo_domain::bail_conflict!(
                "The last system administrator cannot be deactivated; grant the role to someone else first."
            );
        }
        tx.query("UPDATE refresh_tokens SET revoked_at = ?1 WHERE user_id = ?2 AND revoked_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        let personal_tokens = tx
            .query("UPDATE personal_access_tokens SET revoked_at = ?1 WHERE user_id = ?2 AND revoked_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        let invitations = tx
            .query("UPDATE invitations SET revoked_at = ?1 WHERE invited_by_user_id = ?2 AND accepted_at IS NULL AND revoked_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        tx.query("UPDATE password_resets SET used_at = ?1 WHERE user_id = ?2 AND used_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        tx.query("UPDATE email_verifications SET used_at = ?1 WHERE user_id = ?2 AND used_at IS NULL")
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(Some(Deactivation {
            personal_tokens,
            invitations,
        }))
    }

    /// What leaving a person's account involves: what they own, the open tasks and reviews assigned to them, and
    /// what deactivating will end. Reads only.
    pub async fn offboarding_preview(&self, user_id: &str) -> Result<Value> {
        let now = Utc::now().to_rfc3339();
        let tasks = self
            .db
            .read("SELECT t.id, t.workspace_id, w.name, t.title, t.due_at, CAST(CASE WHEN t.artifact_id IS NOT NULL THEN 1 ELSE 0 END AS BIGINT) FROM workspace_tasks t JOIN workspaces w ON w.id = t.workspace_id WHERE t.assignee_user_id = ?1 AND t.status != 'done' ORDER BY w.name, t.due_at IS NULL, t.due_at LIMIT 200")
            .bind(user_id)
            .fetch_all()
            .await?;
        let open_tasks: i64 = self
            .db
            .read("SELECT COUNT(*) FROM workspace_tasks WHERE assignee_user_id = ?1 AND status != 'done'")
            .bind(user_id)
            .scalar()
            .await?;
        let counts = self.offboarding_remaining(user_id, &now).await?;
        let owned = self.owned_places(user_id).await?;
        let tasks = tasks
            .iter()
            .map(|row| {
                Ok(serde_json::json!({
                    "id": row.get::<String>(0)?,
                    "workspace_id": row.get::<String>(1)?,
                    "workspace": row.get::<String>(2)?,
                    "title": row.get::<String>(3)?,
                    "due_at": row.get::<Option<String>>(4)?,
                    "review": row.get::<i64>(5)? == 1,
                }))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(serde_json::json!({
            "owned": owned.into_iter().map(|p| serde_json::json!({"kind":p.kind,"id":p.id,"name":p.name})).collect::<Vec<_>>(),
            "open_tasks": open_tasks,
            "tasks": tasks,
            "sessions": counts["sessions"],
            "personal_tokens": counts["personal_tokens"],
            "invitations": counts["invitations"],
        }))
    }

    /// What of a person's access and work is still live, to confirm an offboarding left nothing behind.
    pub async fn offboarding_remaining(&self, user_id: &str, now: &str) -> Result<Value> {
        let count = |sql: &'static str| async move {
            self.db
                .read(sql)
                .bind(user_id)
                .scalar::<i64>()
                .await
                .map_err(anyhow::Error::from)
        };
        let sessions: i64 = self
            .db
            .read("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?1 AND revoked_at IS NULL AND expires_at > ?2")
            .bind(user_id)
            .bind(now)
            .scalar()
            .await?;
        Ok(serde_json::json!({
            "sessions": sessions,
            "personal_tokens": count("SELECT COUNT(*) FROM personal_access_tokens WHERE user_id = ?1 AND revoked_at IS NULL").await?,
            "invitations": count("SELECT COUNT(*) FROM invitations WHERE invited_by_user_id = ?1 AND accepted_at IS NULL AND revoked_at IS NULL").await?,
            "open_tasks": count("SELECT COUNT(*) FROM workspace_tasks WHERE assignee_user_id = ?1 AND status != 'done'").await?,
            "owned": count("SELECT (SELECT COUNT(*) FROM organization_memberships WHERE user_id = ?1 AND role = 'owner') + (SELECT COUNT(*) FROM workspace_memberships WHERE user_id = ?1 AND role = 'owner')").await?,
        }))
    }

    /// Workspaces where open tasks of `from` exist but `to` has no live membership, so the work could not be handed over.
    pub async fn task_handover_blockers(&self, from: &str, to: &str) -> Result<Vec<String>> {
        let now = Utc::now().to_rfc3339();
        self.db
            .read("SELECT DISTINCT w.name FROM workspace_tasks t JOIN workspaces w ON w.id = t.workspace_id WHERE t.assignee_user_id = ?1 AND t.status != 'done' AND NOT EXISTS (SELECT 1 FROM workspace_memberships wm WHERE wm.workspace_id = t.workspace_id AND wm.user_id = ?2 AND (wm.expires_at IS NULL OR wm.expires_at > ?3)) ORDER BY 1")
            .bind(from)
            .bind(to)
            .bind(now)
            .fetch_all()
            .await?
            .iter()
            .map(|row| Ok(row.get(0)?))
            .collect()
    }

    /// Hands every open task and review of `from` to `to`. The person who made each one stays its creator, so what
    /// they wrote is still theirs; a line in each workspace's activity records the handover. Returns how many moved.
    pub async fn reassign_open_tasks(&self, from: &str, to: &str) -> Result<u64> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let workspaces = tx
            .query("SELECT workspace_id, COUNT(*) FROM workspace_tasks WHERE assignee_user_id = ?1 AND status != 'done' GROUP BY workspace_id")
            .bind(from)
            .fetch_all()
            .await?;
        let moved = tx
            .query("UPDATE workspace_tasks SET assignee_user_id = ?2, updated_at = ?3 WHERE assignee_user_id = ?1 AND status != 'done'")
            .bind(from)
            .bind(to)
            .bind(&now)
            .execute()
            .await?;
        for row in workspaces {
            let (workspace, count) = (row.get::<String>(0)?, row.get::<i64>(1)?);
            tx.query("INSERT INTO workspace_activity (id, workspace_id, actor_user_id, action, subject_type, subject_id, summary, created_at) VALUES (?1, ?2, ?3, 'tasks_reassigned', 'user', ?4, ?5, ?6)")
                .bind(Uuid::new_v4().to_string())
                .bind(&workspace)
                .bind(to)
                .bind(from)
                .bind(format!("{count} open task(s) and review(s) were handed over during offboarding."))
                .bind(&now)
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(moved)
    }

    /// How many other active full system administrators there are.
    pub async fn other_active_system_admins(&self, user_id: &str) -> Result<i64> {
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM users WHERE is_system_admin = 1 AND deactivated_at IS NULL AND id != ?1")
            .bind(user_id)
            .scalar()
            .await?)
    }

    /// Lets a deactivated account sign in again with its own password.
    /// Returns whether it was deactivated. What deactivating ended (sessions,
    /// tokens, invitations) is not brought back.
    pub async fn reactivate_user(&self, user_id: &str) -> Result<bool> {
        let changed = self
            .db
            .write("UPDATE users SET deactivated_at = NULL, updated_at = ?1 WHERE id = ?2 AND deactivated_at IS NOT NULL AND anonymized_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        Ok(changed > 0)
    }

    /// Whether the account has been anonymized.
    pub async fn is_anonymized(&self, user_id: &str) -> Result<bool> {
        let at = self
            .db
            .read("SELECT anonymized_at FROM users WHERE id = ?1")
            .bind(user_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten();
        Ok(at.is_some())
    }

    /// Removes the personal data of a deactivated account, for good: its
    /// address, name and password, picture, memberships, notices, preferences,
    /// assistant conversations and the mail addressed to it. The account row
    /// stays as "Former member", so what it wrote keeps its creator.
    ///
    /// Its address and name are also taken out of the activity summaries and
    /// audit details that name them. Log files and earlier backups are not
    /// rewritten.
    pub async fn anonymize_user(&self, user_id: &str) -> Result<Anonymization> {
        let now = Utc::now().to_rfc3339();
        let backend = self.db.backend();
        let mut tx = self.db.begin().await?;
        let (email, display_name, deactivated_at, anonymized_at) = tx
            .query("SELECT email, display_name, deactivated_at, anonymized_at FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?
            .map(|row| {
                Ok::<_, sqlx::Error>((
                    row.get::<String>(0)?,
                    row.get::<String>(1)?,
                    row.get::<Option<String>>(2)?,
                    row.get::<Option<String>>(3)?,
                ))
            })
            .transpose()?
            .ok_or_else(|| repomemo_domain::not_found!("User was not found."))?;
        if anonymized_at.is_some() {
            repomemo_domain::bail_conflict!("This account is already anonymized.");
        }
        if deactivated_at.is_none() {
            repomemo_domain::bail_conflict!("Deactivate the account before anonymizing it.");
        }
        let owned: i64 = tx
            .query("SELECT (SELECT COUNT(*) FROM organization_memberships WHERE user_id = ?1 AND role = 'owner') + (SELECT COUNT(*) FROM workspace_memberships WHERE user_id = ?1 AND role = 'owner')")
            .bind(user_id)
            .scalar()
            .await?;
        if owned > 0 {
            repomemo_domain::bail_conflict!(
                "This account still owns an organization or a workspace. Transfer the ownership first."
            );
        }

        let mut report = Anonymization::default();
        tx.query("UPDATE system_admin_promotions SET user_id = NULL WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        // Who proposed or approved a glossary term (V0.11.301).
        tx.query("UPDATE glossary_terms SET proposed_by = NULL WHERE proposed_by = ?1")
            .bind(user_id)
            .execute()
            .await?;
        tx.query("UPDATE glossary_terms SET approved_by = NULL WHERE approved_by = ?1")
            .bind(user_id)
            .execute()
            .await?;
        // Text that names them, while the old values are still known.
        let address_in = |column: &str| dialect::position(backend, &format!("lower({column})"), "lower(?1)");
        report.summaries_rewritten += tx
            .query(format!(
                "UPDATE workspace_activity SET summary = replace(summary, ?1, 'a former member') WHERE {} > 0",
                address_in("summary")
            ))
            .bind(&email)
            .execute()
            .await?;
        report.summaries_rewritten += tx
            .query(format!(
                "UPDATE system_audit_events SET detail = replace(detail, ?1, 'a former member') WHERE {} > 0",
                address_in("detail")
            ))
            .bind(&email)
            .execute()
            .await?;
        if display_name.chars().count() >= 3 && display_name != FORMER_MEMBER {
            report.summaries_rewritten += tx
                .query(format!(
                    "UPDATE workspace_activity SET summary = replace(summary, ?1, ?3) WHERE (actor_user_id = ?2 OR (subject_type = 'user' AND subject_id = ?2)) AND {} > 0",
                    dialect::position(backend, "summary", "?1")
                ))
                .bind(&display_name)
                .bind(user_id)
                .bind(FORMER_MEMBER)
                .execute()
                .await?;
            report.summaries_rewritten += tx
                .query(format!(
                    "UPDATE system_audit_events SET detail = replace(detail, ?1, ?3) WHERE actor_user_id = ?2 AND {} > 0",
                    dialect::position(backend, "detail", "?1")
                ))
                .bind(&display_name)
                .bind(user_id)
                .bind(FORMER_MEMBER)
                .execute()
                .await?;
        }

        // Mail waiting for the address goes; mail already handled loses it.
        tx.query("DELETE FROM mail_outbox WHERE lower(to_address) = lower(?1) AND status IN ('queued', 'sending')")
            .bind(&email)
            .execute()
            .await?;
        tx.query("UPDATE mail_outbox SET to_address = '(removed)', subject = '(removed)' WHERE lower(to_address) = lower(?1)")
            .bind(&email)
            .execute()
            .await?;
        tx.query("DELETE FROM invitations WHERE lower(email) = lower(?1)")
            .bind(&email)
            .execute()
            .await?;

        // Their own data.
        report.conversations = tx
            .query("DELETE FROM assistant_conversations WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        // What CAIRN remembered about them is theirs alone (V0.9.51).
        tx.query("DELETE FROM agent_personal_memory WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        tx.query("DELETE FROM agent_personal_memory_settings WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        // And so are the preferences they chose (V0.9.114).
        tx.query("DELETE FROM person_cairn_preferences WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        report.notifications = tx
            .query("DELETE FROM workspace_notifications WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        tx.query("DELETE FROM workspace_membership_removals WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        report.memberships = tx
            .query("DELETE FROM workspace_memberships WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?
            + tx.query("DELETE FROM organization_memberships WHERE user_id = ?1")
                .bind(user_id)
                .execute()
                .await?;
        for statement in [
            "DELETE FROM user_avatars WHERE user_id = ?1",
            "DELETE FROM notification_preferences WHERE user_id = ?1",
            "DELETE FROM mail_digests WHERE user_id = ?1",
            "DELETE FROM email_verifications WHERE user_id = ?1",
            "DELETE FROM password_resets WHERE user_id = ?1",
            "DELETE FROM personal_access_tokens WHERE user_id = ?1",
            "DELETE FROM refresh_tokens WHERE user_id = ?1",
            "DELETE FROM local_device_secrets WHERE user_id = ?1",
            "UPDATE workspace_tasks SET assignee_user_id = NULL WHERE assignee_user_id = ?1",
        ] {
            tx.query(statement).bind(user_id).execute().await?;
        }

        // The row itself: an address nobody can receive mail at, no name, and
        // a password hash that matches nothing.
        let placeholder = format!("former-member-{}@anonymized.invalid", user_id.replace('-', ""));
        tx.query("UPDATE users SET email = ?1, display_name = ?2, password_hash = '!', is_system_admin = 0, is_app_admin = 0, is_cairn_admin = 0, email_unverified_at = NULL, time_zone = NULL, anonymized_at = ?3, updated_at = ?3 WHERE id = ?4")
            .bind(placeholder)
            .bind(FORMER_MEMBER)
            .bind(&now)
            .bind(user_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(report)
    }
}
