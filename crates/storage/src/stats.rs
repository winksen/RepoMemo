//! Figures computed by the database instead of by loading rows: the artifact
//! query (roadmap P2), the workspace figures (P3), the dashboard (P4) and the
//! content version that map and health caches are keyed by (P5).

use super::*;
use std::collections::BTreeMap;

/// What the artifact query asks for. Text and languages are compared without
/// regard to case.
#[derive(Debug, Clone, Default)]
pub struct ArtifactQuery {
    pub workspace_id: String,
    /// Part of the title or path.
    pub text: String,
    pub artifact_types: Vec<ArtifactType>,
    pub languages: Vec<String>,
    pub source_ids: Vec<String>,
    /// Only indexed (`true`) or only not yet indexed (`false`) files.
    pub indexed: Option<bool>,
    /// Only the files in this folder.
    pub in_folder: Option<String>,
    /// Only the files that are in no folder (ignored when `in_folder` is set).
    pub top_level_only: bool,
    /// Leave out the files a repository tracks (they are browsed with the repository).
    pub ledger_only: bool,
    /// Only the files that carry this label.
    pub label_id: Option<String>,
    /// Kinds of file, any one of which a file may be (empty for every kind).
    pub kinds: Vec<KindFilter>,
    /// A page of this many files; `None` returns every match.
    pub limit: Option<i64>,
    pub offset: i64,
    pub after_id: Option<String>,
    /// What the files are ordered by (V0.9.136); `None` keeps the newest change first, then the path.
    pub sort: Option<ArtifactSort>,
    /// With a sort: largest, latest or last in the alphabet first.
    pub descending: bool,
    /// Only files changed at or after this time (an RFC 3339 time, or a date).
    pub modified_after: Option<String>,
    /// Only files changed before this time (an RFC 3339 time, or a date).
    pub modified_before: Option<String>,
    /// Only files of at least this many bytes.
    pub min_bytes: Option<i64>,
    /// Leave out the files of a quarantined connector (V0.8.2), as every read path of CAIRN does.
    pub hide_quarantined: bool,
}

/// How the artifact query orders its page. A closed set: what a request says is mapped to one of these, so no text from a request
/// ever reaches the `ORDER BY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactSort {
    Size,
    Modified,
    Created,
    Title,
}

impl ArtifactSort {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "size" => Some(Self::Size),
            "modified" | "updated" => Some(Self::Modified),
            "created" => Some(Self::Created),
            "title" | "name" => Some(Self::Title),
            _ => None,
        }
    }

    /// The expression the sort reads, for the table (or the cursor's alias) it is read from.
    fn column(self, table: &str) -> String {
        match self {
            Self::Size => format!("{table}.size_bytes"),
            Self::Modified => format!("{table}.updated_at"),
            Self::Created => format!("{table}.created_at"),
            Self::Title => format!("lower({table}.title)"),
        }
    }
}

/// One kind of file: all of these hold together. A web view of the evidence section (Word files,
/// Markdown, plain text) is a kind; several kinds are alternatives.
#[derive(Debug, Clone, Default)]
pub struct KindFilter {
    pub artifact_types: Vec<ArtifactType>,
    pub not_artifact_types: Vec<ArtifactType>,
    /// The path ends in one of these (letters and digits only, without the dot).
    pub extensions: Vec<String>,
    /// The path ends in none of these.
    pub not_extensions: Vec<String>,
}

/// Counts and sizes of a workspace's artifacts.
#[derive(Debug, Clone, Default)]
pub struct ArtifactStats {
    pub indexed: i64,
    pub total_bytes: i64,
    pub indexed_bytes: i64,
    pub created_since: i64,
    pub updated_since: i64,
    /// `(type, files, bytes)`
    pub by_type: Vec<(ArtifactType, i64, i64)>,
    /// `(language, files)` for files that have one.
    pub by_language: Vec<(String, i64)>,
}

/// The figures of one workspace shown on the dashboard.
#[derive(Debug, Clone, Default)]
pub struct DashboardCounts {
    pub workspace_id: String,
    pub artifacts: i64,
    /// Tasks that are open or in progress.
    pub active_tasks: i64,
    pub memory_cards: i64,
    /// The size in bytes of the files stored.
    pub artifact_bytes: i64,
}

/// How a workspace's files and tasks divide, for the dashboard (V0.14.172).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DashboardBreakdown {
    /// Files by their type, without the record a linked repository has for itself or files since removed from one.
    pub files_by_type: BTreeMap<String, i64>,
    /// Code files by their language; `Unspecified` where none is known.
    pub code_by_language: BTreeMap<String, i64>,
    /// Files by review status; a file nobody marked is `active`.
    pub files_by_review: BTreeMap<String, i64>,
    /// Open and in-progress tasks by priority.
    pub tasks_by_priority: BTreeMap<String, i64>,
    /// Files whose text is indexed, out of all that `files_by_review` counts.
    pub indexed_files: i64,
    pub overdue_tasks: i64,
    pub blocked_tasks: i64,
    /// Tasks completed since the day asked for.
    pub done_tasks: i64,
}

/// A figure the dashboard counts for a workspace beyond the ones in [`DashboardCounts`], named so that the table it reads
/// is never text from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashboardCount {
    /// Symbols extracted from the workspace's code.
    Symbols,
    /// Uploads and linked repositories.
    Sources,
}

impl DashboardCount {
    fn table(self) -> &'static str {
        match self {
            Self::Symbols => "symbols",
            Self::Sources => "sources",
        }
    }
}

fn push_in(query: &mut db::Statement, column: &str, values: Vec<impl Into<db::Val>>) {
    query.push(format!(" AND {column} IN ")).push_list(values);
}

fn push_artifact_filters(query: &mut db::Statement, backend: dialect::Backend, request: &ArtifactQuery) {
    query.push(" WHERE artifacts.workspace_id = ");
    query.push_bind(&request.workspace_id);
    if !request.text.is_empty() {
        let text = query.value(request.text.to_lowercase());
        query.push(format!(
            " AND ({} > 0 OR {} > 0)",
            dialect::position(backend, "lower(artifacts.title)", &text),
            dialect::position(backend, "lower(artifacts.path)", &text)
        ));
    }
    if !request.artifact_types.is_empty() {
        push_in(
            query,
            "artifacts.type",
            request.artifact_types.iter().map(artifact_type_to_db).collect(),
        );
    }
    if !request.languages.is_empty() {
        push_in(
            query,
            "lower(artifacts.language)",
            request
                .languages
                .iter()
                .map(|language| language.to_lowercase())
                .collect(),
        );
    }
    if !request.source_ids.is_empty() {
        push_in(query, "artifacts.source_id", request.source_ids.clone());
    }
    match request.indexed {
        Some(true) => {
            query.push(" AND artifacts.indexed_at IS NOT NULL");
        }
        Some(false) => {
            query.push(" AND artifacts.indexed_at IS NULL");
        }
        None => {}
    }
    if let Some(folder) = &request.in_folder {
        query.push(" AND artifacts.folder_id = ");
        query.push_bind(folder);
    } else if request.top_level_only {
        query.push(" AND artifacts.folder_id IS NULL");
    }
    if let Some(label) = &request.label_id {
        query.push(" AND EXISTS (SELECT 1 FROM artifact_labels WHERE artifact_labels.artifact_id = artifacts.id AND artifact_labels.label_id = ");
        query.push_bind(label);
        query.push(")");
    }
    if request.ledger_only {
        query.push(" AND NOT EXISTS (SELECT 1 FROM repo_files WHERE repo_files.artifact_id = artifacts.id)");
    }
    if request.hide_quarantined {
        query.push(" AND ");
        query.push(super::connector_quarantine::NOT_QUARANTINED);
    }
    if let Some(after) = &request.modified_after {
        query.push(" AND artifacts.updated_at >= ");
        query.push_bind(after);
    }
    if let Some(before) = &request.modified_before {
        query.push(" AND artifacts.updated_at < ");
        query.push_bind(before);
    }
    if let Some(bytes) = request.min_bytes {
        query.push(" AND artifacts.size_bytes >= ");
        query.push_bind(bytes);
    }
    if !request.kinds.is_empty() {
        query.push(" AND (");
        for (index, kind) in request.kinds.iter().enumerate() {
            query.push(if index == 0 { "(1 = 1" } else { " OR (1 = 1" });
            if !kind.artifact_types.is_empty() {
                push_in(
                    query,
                    "artifacts.type",
                    kind.artifact_types.iter().map(artifact_type_to_db).collect(),
                );
            }
            if !kind.not_artifact_types.is_empty() {
                query
                    .push(" AND artifacts.type NOT IN ")
                    .push_list(kind.not_artifact_types.iter().map(artifact_type_to_db));
            }
            push_extensions(query, &kind.extensions, false);
            push_extensions(query, &kind.not_extensions, true);
            query.push(")");
        }
        query.push(")");
    }
}

/// `AND (path ends in one of these)`, or with `negate` none of them. Only letters and digits of an
/// extension are used, so what arrives from a client can never be a pattern of its own.
fn push_extensions(query: &mut db::Statement, extensions: &[String], negate: bool) {
    let patterns: Vec<String> = extensions
        .iter()
        .map(|extension| {
            extension
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .filter(|extension| !extension.is_empty())
        .map(|extension| format!("%.{extension}"))
        .collect();
    if patterns.is_empty() {
        return;
    }
    query.push(if negate { " AND NOT (" } else { " AND (" });
    for (index, pattern) in patterns.into_iter().enumerate() {
        if index > 0 {
            query.push(" OR ");
        }
        query.push("lower(artifacts.path) LIKE ");
        query.push_bind(pattern);
    }
    query.push(")");
}

impl StorageEngine {
    /// The files that match, newest change first, and how many match in all
    /// (the page is cut after counting).
    pub async fn query_artifacts(&self, request: &ArtifactQuery) -> Result<(Vec<ArtifactSummary>, i64)> {
        let mut count = db::Statement::new("SELECT COUNT(*) FROM artifacts");
        push_artifact_filters(&mut count, self.db.backend(), request);
        let total = self.db.read_statement(count).scalar().await?;

        let mut rows = db::Statement::new(
            r#"SELECT artifacts.id, artifacts.workspace_id, artifacts.source_id, sources.name AS source_name,
                 artifacts.type AS artifact_type, artifacts.title, artifacts.path, artifacts.content_hash,
                 artifacts.mime_type, artifacts.language, artifacts.size_bytes, artifacts.created_at,
                 artifacts.updated_at, artifacts.indexed_at
               FROM artifacts JOIN sources ON sources.id = artifacts.source_id"#,
        );
        push_artifact_filters(&mut rows, self.db.backend(), request);
        if let Some(after_id) = &request.after_id {
            rows.push(" AND EXISTS (SELECT 1 FROM artifacts cursor WHERE cursor.id = ")
                .push_bind(after_id.clone());
            match request.sort {
                // A sorted page continues after the cursor in the sort's own order, with the id breaking ties.
                Some(sort) => {
                    let (column, cursor_column) = (sort.column("artifacts"), sort.column("cursor"));
                    let beyond = if request.descending { "<" } else { ">" };
                    rows.push(format!(
                        " AND cursor.workspace_id = artifacts.workspace_id AND ({column} {beyond} {cursor_column} OR ({column} = {cursor_column} AND artifacts.id > cursor.id)))"
                    ));
                }
                None => {
                    rows.push(" AND cursor.workspace_id = artifacts.workspace_id AND (artifacts.updated_at < cursor.updated_at OR (artifacts.updated_at = cursor.updated_at AND artifacts.path > cursor.path) OR (artifacts.updated_at = cursor.updated_at AND artifacts.path = cursor.path AND artifacts.id > cursor.id)))");
                }
            }
        }
        match request.sort {
            Some(sort) => {
                rows.push(format!(
                    " ORDER BY {} {}, artifacts.id ASC",
                    sort.column("artifacts"),
                    if request.descending { "DESC" } else { "ASC" }
                ));
            }
            None => {
                rows.push(" ORDER BY artifacts.updated_at DESC, artifacts.path ASC, artifacts.id ASC");
            }
        }
        if let Some(limit) = request.limit {
            rows.push(" LIMIT ");
            rows.push_bind(limit.max(1));
            rows.push(" OFFSET ");
            rows.push_bind(request.offset.max(0));
        }
        let page = self
            .db
            .read_statement(rows)
            .fetch_all_as::<ArtifactSummaryRow>()
            .await?;
        Ok((page.into_iter().map(ArtifactSummary::from).collect(), total))
    }

    /// Counts and sizes by type and language, and how many files were created
    /// and updated since `since` (an RFC 3339 time).
    pub async fn workspace_artifact_stats(&self, workspace_id: &str, since: &str) -> Result<ArtifactStats> {
        let rows = self
            .db
            .read(
                r#"SELECT type, COUNT(*), CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT), COUNT(indexed_at),
                 CAST(COALESCE(SUM(CASE WHEN indexed_at IS NOT NULL THEN size_bytes ELSE 0 END), 0) AS BIGINT),
                 COUNT(CASE WHEN created_at >= ?2 THEN 1 END), COUNT(CASE WHEN updated_at >= ?2 THEN 1 END)
               FROM artifacts WHERE workspace_id = ?1 GROUP BY type ORDER BY type"#,
            )
            .bind(workspace_id)
            .bind(since)
            .fetch_all_as::<(String, i64, i64, i64, i64, i64, i64)>()
            .await?;
        let mut stats = ArtifactStats::default();
        for (artifact_type, files, bytes, indexed, indexed_bytes, created_since, updated_since) in rows {
            stats.indexed += indexed;
            stats.total_bytes += bytes;
            stats.indexed_bytes += indexed_bytes;
            stats.created_since += created_since;
            stats.updated_since += updated_since;
            stats
                .by_type
                .push((artifact_type_from_db(&artifact_type), files, bytes));
        }
        stats.by_language = self
            .db
            .read(
                r#"SELECT language, COUNT(*) FROM artifacts
               WHERE workspace_id = ?1 AND language IS NOT NULL AND trim(language) != ''
               GROUP BY language ORDER BY language"#,
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, i64)>()
            .await?;
        Ok(stats)
    }

    /// The repositories, the reviews of the last days and the copies of files a workspace holds (V0.3.18).
    /// `reviewed_since` is an RFC 3339 time.
    pub async fn workspace_review_figures(
        &self,
        workspace_id: &str,
        reviewed_since: &str,
    ) -> Result<WorkspaceReviewFigures> {
        let (repositories, in_sync) = self.db.read(format!(
            "SELECT COUNT(*), COUNT(CASE WHEN status = 'ready' THEN 1 END) FROM sources WHERE workspace_id = ?1 AND type = 'git_repo' AND NOT {}",
            super::repo::is_linked_folder(self.db.backend())
        ))
        .bind(workspace_id)
        .fetch_one_as::<(i64, i64)>()
        .await?;
        let reviewed_recently = self.db.read(
            "SELECT COUNT(*) FROM artifact_lifecycle WHERE workspace_id = ?1 AND reviewed_at IS NOT NULL AND reviewed_at >= ?2",
        )
        .bind(workspace_id)
        .bind(reviewed_since)
        .scalar::<i64>()
        .await?;
        // A repository's own overview is not a file that repeats another.
        let duplicate_files = self
            .db
            .read(
                r#"SELECT CAST(COALESCE(SUM(copies - 1), 0) AS BIGINT) FROM (
                 SELECT COUNT(*) AS copies FROM artifacts
                 WHERE workspace_id = ?1 AND type != 'repository'
                 GROUP BY content_hash HAVING COUNT(*) > 1
               ) AS repeated"#,
            )
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        Ok(WorkspaceReviewFigures {
            repositories,
            repositories_in_sync: in_sync,
            reviewed_recently,
            duplicate_files,
        })
    }

    /// `(SELECT … ?1)` over a list of workspaces, and the list to bind as `?1`.
    fn named_workspaces(&self, workspace_ids: &[String]) -> Result<(String, String)> {
        let items = dialect::json_items(self.db.backend(), "?1", "$");
        Ok((
            format!("(SELECT value FROM {items})"),
            serde_json::to_string(workspace_ids)?,
        ))
    }

    /// The dashboard figures of several workspaces in three queries.
    pub async fn dashboard_counts(&self, workspace_ids: &[String]) -> Result<Vec<DashboardCounts>> {
        if workspace_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut by_workspace: HashMap<String, DashboardCounts> = workspace_ids
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    DashboardCounts {
                        workspace_id: id.clone(),
                        ..Default::default()
                    },
                )
            })
            .collect();
        let (named, ids) = self.named_workspaces(workspace_ids)?;
        for (table, condition) in [
            ("artifacts", ""),
            ("memory_cards", ""),
            ("workspace_tasks", " AND status IN ('open', 'in_progress')"),
        ] {
            let totals = self
                .db
                .read(format!(
                    "SELECT workspace_id, COUNT(*) FROM {table} WHERE workspace_id IN {named}{condition} GROUP BY workspace_id"
                ))
                .bind(&ids)
                .fetch_all_as::<(String, i64)>()
                .await?;
            for (workspace_id, total) in totals {
                let Some(entry) = by_workspace.get_mut(&workspace_id) else {
                    continue;
                };
                match table {
                    "artifacts" => entry.artifacts = total,
                    "memory_cards" => entry.memory_cards = total,
                    _ => entry.active_tasks = total,
                }
            }
        }
        // The bytes of the files, in one more query over the same table.
        let sizes = self
            .db
            .read(format!(
                "SELECT workspace_id, CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) FROM artifacts WHERE workspace_id IN {named} GROUP BY workspace_id"
            ))
            .bind(&ids)
            .fetch_all_as::<(String, i64)>()
            .await?;
        for (workspace_id, bytes) in sizes {
            if let Some(entry) = by_workspace.get_mut(&workspace_id) {
                entry.artifact_bytes = bytes;
            }
        }
        Ok(workspace_ids.iter().filter_map(|id| by_workspace.remove(id)).collect())
    }

    /// Files stored, and their bytes, per workspace and per UTC day since `since_day` (`YYYY-MM-DD`), in one query: the days and the
    /// workspaces that stored nothing are not in the answer. It reads the `artifacts` table only, for the workspaces named.
    pub async fn dashboard_evidence_days(
        &self,
        workspace_ids: &[String],
        since_day: &str,
    ) -> Result<HashMap<String, Vec<(String, i64, i64)>>> {
        let mut days: HashMap<String, Vec<(String, i64, i64)>> = HashMap::new();
        if workspace_ids.is_empty() {
            return Ok(days);
        }
        let (named, ids) = self.named_workspaces(workspace_ids)?;
        let rows = self
            .db
            .read(format!(
                "SELECT workspace_id, substr(created_at, 1, 10) AS day, COUNT(*), CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) \
                 FROM artifacts WHERE workspace_id IN {named} AND created_at >= ?2 GROUP BY workspace_id, day ORDER BY day, workspace_id"
            ))
            .bind(ids)
            .bind(since_day)
            .fetch_all_as::<(String, String, i64, i64)>()
            .await?;
        for (workspace_id, day, total, bytes) in rows {
            days.entry(workspace_id).or_default().push((day, total, bytes));
        }
        Ok(days)
    }

    /// The breakdowns of several workspaces in one query; a workspace with no file and no task is not in the answer.
    pub async fn dashboard_breakdown(
        &self,
        workspace_ids: &[String],
        done_since: &str,
    ) -> Result<HashMap<String, DashboardBreakdown>> {
        let mut breakdowns: HashMap<String, DashboardBreakdown> = HashMap::new();
        if workspace_ids.is_empty() {
            return Ok(breakdowns);
        }
        let (named, ids) = self.named_workspaces(workspace_ids)?;
        let overdue = crate::task_query::overdue_sql("due_at", Utc::now());
        // A repository's files are files of their own; its overview record is not one more, nor is a file it no longer tracks.
        let kept = "type != 'repository' AND NOT EXISTS (SELECT 1 FROM repo_files WHERE repo_files.artifact_id = artifacts.id AND repo_files.removed_at IS NOT NULL)";
        let rows = self
            .db
            .read(format!(
                "SELECT workspace_id, 'type' AS kind, type AS name, COUNT(*) FROM artifacts WHERE workspace_id IN {named} AND {kept} GROUP BY workspace_id, type \
                 UNION ALL SELECT workspace_id, 'language', COALESCE(NULLIF(language, ''), 'Unspecified'), COUNT(*) FROM artifacts WHERE workspace_id IN {named} AND type = 'code_file' AND {kept} GROUP BY 1, 3 \
                 UNION ALL SELECT artifacts.workspace_id, 'review', COALESCE(artifact_lifecycle.status, 'active'), COUNT(*) FROM artifacts \
                   LEFT JOIN artifact_lifecycle ON artifact_lifecycle.artifact_id = artifacts.id WHERE artifacts.workspace_id IN {named} GROUP BY 1, 3 \
                 UNION ALL SELECT workspace_id, 'indexed', '', COUNT(*) FROM artifacts WHERE workspace_id IN {named} AND indexed_at IS NOT NULL GROUP BY workspace_id \
                 UNION ALL SELECT workspace_id, 'priority', priority, COUNT(*) FROM workspace_tasks WHERE workspace_id IN {named} AND status IN ('open', 'in_progress') GROUP BY workspace_id, priority \
                 UNION ALL SELECT workspace_id, 'overdue', '', COUNT(*) FROM workspace_tasks WHERE workspace_id IN {named} AND status != 'done' AND {overdue} GROUP BY workspace_id \
                 UNION ALL SELECT workspace_id, 'blocked', '', COUNT(*) FROM workspace_tasks WHERE workspace_id IN {named} AND status = 'blocked' GROUP BY workspace_id \
                 UNION ALL SELECT workspace_id, 'done', '', COUNT(*) FROM workspace_tasks WHERE workspace_id IN {named} AND status = 'done' AND completed_at >= ?2 GROUP BY workspace_id"
            ))
            .bind(ids)
            .bind(done_since)
            .fetch_all_as::<(String, String, String, i64)>()
            .await?;
        for (workspace_id, kind, name, total) in rows {
            let entry = breakdowns.entry(workspace_id).or_default();
            match kind.as_str() {
                "type" => _ = entry.files_by_type.insert(name, total),
                "language" => _ = entry.code_by_language.insert(name, total),
                "review" => _ = entry.files_by_review.insert(name, total),
                "priority" => _ = entry.tasks_by_priority.insert(name, total),
                "indexed" => entry.indexed_files = total,
                "overdue" => entry.overdue_tasks = total,
                "blocked" => entry.blocked_tasks = total,
                _ => entry.done_tasks = total,
            }
        }
        Ok(breakdowns)
    }

    /// One more figure of the dashboard for several workspaces, in one query: the workspaces that have none are not in
    /// the answer.
    pub async fn dashboard_count(
        &self,
        what: DashboardCount,
        workspace_ids: &[String],
    ) -> Result<HashMap<String, i64>> {
        if workspace_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let (named, ids) = self.named_workspaces(workspace_ids)?;
        let counts = self
            .db
            .read(format!(
                "SELECT workspace_id, COUNT(*) FROM {} WHERE workspace_id IN {named} GROUP BY workspace_id",
                what.table()
            ))
            .bind(ids)
            .fetch_all_as::<(String, i64)>()
            .await?;
        Ok(counts.into_iter().collect())
    }

    /// Bytes of evidence a workspace holds: its files' sizes, and the earlier
    /// versions kept of files that were uploaded again.
    pub async fn workspace_stored_bytes(&self, workspace_id: &str) -> Result<i64> {
        Ok(self
            .db
            .read(
                r#"
            SELECT CAST((SELECT COALESCE(SUM(size_bytes), 0) FROM artifacts WHERE workspace_id = ?1)
                 + (SELECT COALESCE(SUM(size_bytes), 0) FROM artifact_versions WHERE workspace_id = ?1) AS BIGINT)
            "#,
            )
            .bind(workspace_id)
            .scalar::<i64>()
            .await?)
    }

    /// The owners of every workspace, as (workspace, its name, owner).
    pub async fn workspace_owners(&self) -> Result<Vec<(String, String, String)>> {
        Ok(self
            .db
            .read(
                r#"
            SELECT workspaces.id, workspaces.name, workspace_memberships.user_id
            FROM workspaces JOIN workspace_memberships ON workspace_memberships.workspace_id = workspaces.id
            WHERE workspace_memberships.role = 'owner' ORDER BY workspaces.id, workspace_memberships.user_id
            "#,
            )
            .fetch_all_as()
            .await?)
    }

    /// The titles and sizes of a workspace's largest files, the largest first.
    pub async fn largest_files(&self, workspace_id: &str, limit: i64) -> Result<Vec<(String, i64)>> {
        Ok(self
            .db
            .read(
                "SELECT title, size_bytes FROM artifacts WHERE workspace_id = ?1 ORDER BY size_bytes DESC, id LIMIT ?2",
            )
            .bind(workspace_id)
            .bind(limit)
            .fetch_all_as()
            .await?)
    }

    /// Whether a person was told this about a workspace since a time.
    pub async fn was_notified(
        &self,
        user_id: &str,
        workspace_id: &str,
        notification_type: &str,
        title: &str,
        since: &str,
    ) -> Result<bool> {
        let told = self
            .db
            .read(
                r#"
            SELECT 1 FROM workspace_notifications
            WHERE user_id = ?1 AND workspace_id = ?2 AND notification_type = ?3 AND title = ?4 AND created_at > ?5 LIMIT 1
            "#,
            )
            .bind(user_id)
            .bind(workspace_id)
            .bind(notification_type)
            .bind(title)
            .bind(since)
            .scalar_optional::<i64>()
            .await?;
        Ok(told.is_some())
    }

    /// What a workspace's stored files come to by what they are kept for: its evidence, the earlier versions and the trash.
    pub async fn workspace_bytes_by_use(&self, workspace_id: &str) -> Result<(i64, i64, i64)> {
        let in_trash = dialect::json_text(self.db.backend(), "payload_json", "$.artifact.size_bytes");
        Ok(self
            .db
            .read(format!(
                "SELECT CAST((SELECT COALESCE(SUM(size_bytes), 0) FROM artifacts WHERE workspace_id = ?1) AS BIGINT),
                    CAST((SELECT COALESCE(SUM(size_bytes), 0) FROM artifact_versions WHERE workspace_id = ?1) AS BIGINT),
                    CAST((SELECT COALESCE(SUM(CAST({in_trash} AS BIGINT)), 0) FROM trash_items
                          WHERE workspace_id = ?1 AND kind = 'artifact') AS BIGINT)"
            ))
            .bind(workspace_id)
            .fetch_one_as()
            .await?)
    }

    /// Workspaces the person owns.
    pub async fn count_owned_workspaces(&self, user_id: &str) -> Result<i64> {
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM workspace_memberships WHERE user_id = ?1 AND role = 'owner'")
            .bind(user_id)
            .scalar::<i64>()
            .await?)
    }

    /// Which database holds the data, its size and connections, for System › Overview.
    pub async fn database_state(&self) -> Result<DatabaseState> {
        let mut state = self.db.state().await?;
        if !self.on_postgres() {
            let size = |name: &str| std::fs::metadata(self.db_dir.join(name)).map_or(0, |metadata| metadata.len());
            state.bytes = size(DATABASE_FILE);
            state.log_bytes = size(&format!("{DATABASE_FILE}-wal"));
        }
        Ok(state)
    }

    /// Writes a consistent copy of the database to `target`, which must not
    /// exist. Reads and writes carry on while it is made.
    ///
    /// SQLite is copied as a database file (`None`). PostgreSQL is dumped with `pg_dump`, and the answer names the schema in it.
    pub async fn snapshot_database(&self, target: &Path) -> Result<Option<String>> {
        if let Some(url) = &self.database_url {
            let schema = self.db.read("SELECT current_schema()::text").scalar::<String>().await?;
            pg_tools::dump(url, &schema, target)
                .await
                .context("the database could not be dumped")?;
            return Ok(Some(schema));
        }
        let target = target.to_str().context("the backup path is not valid text")?;
        self.db
            .copy_into(target)
            .await
            .context("the database snapshot could not be written")?;
        Ok(None)
    }

    /// A short text that changes whenever something the knowledge map or
    /// Workspace Health is computed from changes: files and their index,
    /// passages, vectors, memory cards and their links, evidence states,
    /// health decisions and the providers.
    pub async fn workspace_content_version(&self, workspace_id: &str) -> Result<String> {
        let row = self.db.read(
            r#"SELECT
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') || ':' || COALESCE(MAX(indexed_at), '')
                    || ':' || COALESCE(SUM(index_version), 0)
                    FROM artifacts WHERE workspace_id = ?1),
                 (SELECT CAST(COUNT(*) AS TEXT) FROM chunks WHERE workspace_id = ?1),
                 (SELECT CAST(COUNT(*) AS TEXT) FROM chunk_embeddings WHERE workspace_id = ?1),
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM memory_cards WHERE workspace_id = ?1),
                 (SELECT CAST(COUNT(*) AS TEXT) FROM links WHERE workspace_id = ?1),
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM artifact_lifecycle WHERE workspace_id = ?1),
                 (SELECT CAST(COUNT(*) AS TEXT) FROM workspace_health_actions WHERE workspace_id = ?1),
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM provider_settings WHERE workspace_id = ?1),
                 (SELECT CAST(COUNT(*) AS TEXT) FROM repo_files WHERE removed_at IS NULL AND artifact_id IN
                    (SELECT id FROM artifacts WHERE workspace_id = ?1))"#,
        )
        .bind(workspace_id)
        .fetch_one()
        .await?;
        let parts = (0..row.len())
            .map(|index| row.get(index))
            .collect::<Result<Vec<String>, _>>()?;
        Ok(parts.join("|"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_are_written_as_bound_parameters() {
        let request = ArtifactQuery {
            workspace_id: "w".to_owned(),
            text: "Read".to_owned(),
            languages: vec!["Markdown".to_owned()],
            indexed: Some(true),
            ..Default::default()
        };
        let mut query = db::Statement::new("SELECT 1 FROM artifacts");
        push_artifact_filters(&mut query, dialect::Backend::Sqlite, &request);
        let sql = query.sql();
        assert!(sql.contains("instr(lower(artifacts.title),?"));
        assert!(sql.contains("lower(artifacts.language) IN (?"));
        assert!(sql.contains("artifacts.indexed_at IS NOT NULL"));
        assert!(!sql.contains("Markdown"), "values never enter the statement text");
    }
    crate::tests_postgres::on_both! {
        async fn files_are_filtered_ordered_paged_and_counted(storage) {
            let (user, workspace, guide) = crate::tests_postgres::person_workspace_file(storage, "Guide.md").await;
            let other = storage.create_workspace("Other").await.unwrap().id;
            let notes = crate::tests_postgres::add_file(storage, &workspace, "notes.txt").await;
            let code = crate::tests_postgres::add_file(storage, &workspace, "main.rs").await;
            for (id, kind, language, bytes, time) in [
                (&guide, "markdown_doc", "Markdown", 10_i64, "2026-12-01T00:00:00+00:00"),
                (&notes, "file", "", 30, "2026-12-02T00:00:00+00:00"),
                (&code, "code_file", "Rust", 20, "2026-12-03T00:00:00+00:00"),
            ] {
                storage
                    .db
                    .write("UPDATE artifacts SET type = ?2, language = ?3, size_bytes = ?4, created_at = ?5, updated_at = ?5 WHERE id = ?1")
                    .bind(id)
                    .bind(kind)
                    .bind(language)
                    .bind(bytes)
                    .bind(time)
                    .execute()
                    .await
                    .unwrap();
            }
            storage.db.write("UPDATE artifacts SET indexed_at = '2026-12-04' WHERE id = ?1").bind(&code).execute().await.unwrap();
            let folder = storage.create_folder(&workspace, None, "Docs", None).await.unwrap().id;
            storage.set_artifact_folder(&guide, Some(&folder)).await.unwrap();
            storage.db.write("UPDATE artifacts SET updated_at = '2026-12-01T00:00:00+00:00' WHERE id = ?1").bind(&guide).execute().await.unwrap();

            let all = || ArtifactQuery { workspace_id: workspace.clone(), ..Default::default() };
            let kind = |extensions: &[&str], not: &[&str]| KindFilter {
                extensions: extensions.iter().map(|text| (*text).to_owned()).collect(),
                not_extensions: not.iter().map(|text| (*text).to_owned()).collect(),
                ..Default::default()
            };
            let source = storage.get_artifact(&guide).await.unwrap().summary.source_id;
            let (g, n, c) = ("Guide.md", "notes.txt", "main.rs");
            let mut typed = kind(&[], &[]);
            typed.not_artifact_types = vec![ArtifactType::CodeFile, ArtifactType::File];
            for (request, expected) in [
                (all(), vec![c, n, g]),
                (ArtifactQuery { text: "GUIDE".into(), ..all() }, vec![g]),
                (ArtifactQuery { artifact_types: vec![ArtifactType::File, ArtifactType::CodeFile], ..all() }, vec![c, n]),
                (ArtifactQuery { languages: vec!["rust".into()], ..all() }, vec![c]),
                (ArtifactQuery { source_ids: vec!["none".into()], ..all() }, vec![]),
                (ArtifactQuery { source_ids: vec![source], ..all() }, vec![c, n, g]),
                (ArtifactQuery { indexed: Some(true), ..all() }, vec![c]),
                (ArtifactQuery { indexed: Some(false), ..all() }, vec![n, g]),
                (ArtifactQuery { in_folder: Some(folder.clone()), ..all() }, vec![g]),
                (ArtifactQuery { top_level_only: true, ..all() }, vec![c, n]),
                (ArtifactQuery { label_id: Some("none".into()), ..all() }, vec![]),
                (ArtifactQuery { ledger_only: true, hide_quarantined: true, ..all() }, vec![c, n, g]),
                (ArtifactQuery { modified_after: Some("2026-12-02".into()), modified_before: Some("2026-12-03".into()), ..all() }, vec![n]),
                (ArtifactQuery { min_bytes: Some(20), ..all() }, vec![c, n]),
                (ArtifactQuery { kinds: vec![kind(&["MD"], &[]), kind(&["txt"], &[])], ..all() }, vec![n, g]),
                (ArtifactQuery { kinds: vec![kind(&[], &["md", "txt"])], ..all() }, vec![c]),
                (ArtifactQuery { kinds: vec![typed], ..all() }, vec![g]),
                (ArtifactQuery { sort: Some(ArtifactSort::Size), descending: true, ..all() }, vec![n, c, g]),
                (ArtifactQuery { sort: Some(ArtifactSort::Title), ..all() }, vec![g, c, n]),
                (ArtifactQuery { sort: Some(ArtifactSort::Title), after_id: Some(guide.clone()), ..all() }, vec![c, n]),
                (ArtifactQuery { after_id: Some(notes.clone()), ..all() }, vec![g]),
            ] {
                let (page, _) = storage.query_artifacts(&request).await.unwrap();
                assert_eq!(page.iter().map(|file| file.title.as_str()).collect::<Vec<_>>(), expected, "{request:?}");
            }
            let (page, total) = storage.query_artifacts(&ArtifactQuery { limit: Some(1), offset: 1, ..all() }).await.unwrap();
            assert_eq!((page.len(), page[0].title.as_str(), total), (1, n, 3));

            let stats = storage.workspace_artifact_stats(&workspace, "2026-12-02").await.unwrap();
            assert_eq!((stats.indexed, stats.total_bytes, stats.indexed_bytes), (1, 60, 20));
            assert_eq!((stats.created_since, stats.updated_since, stats.by_type.len()), (2, 2, 3));
            assert_eq!(stats.by_language, [("Markdown".to_owned(), 1), ("Rust".to_owned(), 1)]);
            storage.db.write("UPDATE artifacts SET content_hash = (SELECT MIN(hash) FROM blobs)").execute().await.unwrap();
            let figures = storage.workspace_review_figures(&workspace, "2026-01-01").await.unwrap();
            assert_eq!((figures.repositories, figures.repositories_in_sync, figures.duplicate_files), (0, 0, 2));

            let ids = [workspace.clone(), other.clone()];
            let counts = storage.dashboard_counts(&ids).await.unwrap();
            assert_eq!((counts[0].artifacts, counts[0].artifact_bytes, counts[1].artifacts), (3, 60, 0));
            let days = storage.dashboard_evidence_days(&ids, "2026-12-02").await.unwrap();
            assert_eq!(
                days[&workspace],
                [("2026-12-02".to_owned(), 1, 30), ("2026-12-03".to_owned(), 1, 20)]
            );
            let breakdown = &storage.dashboard_breakdown(&ids, "2026-01-01").await.unwrap()[&workspace];
            assert_eq!(breakdown.files_by_type.values().sum::<i64>(), 3);
            assert_eq!(breakdown.files_by_review["active"], 3);
            assert_eq!(breakdown.code_by_language.values().sum::<i64>(), *breakdown.files_by_type.get("code_file").unwrap_or(&0));
            assert_eq!((breakdown.overdue_tasks, breakdown.done_tasks), (0, 0));
            assert_eq!(storage.dashboard_count(DashboardCount::Sources, &ids).await.unwrap()[&workspace], 1);
            assert_eq!(storage.workspace_stored_bytes(&workspace).await.unwrap(), 60);
            assert_eq!(storage.count_owned_workspaces(&user).await.unwrap(), 0);
            assert_eq!(
                storage.workspace_content_version(&other).await.unwrap(),
                "0:::0|0|0|0:|0|0:|0|0:|0"
            );
        }
    }
}
