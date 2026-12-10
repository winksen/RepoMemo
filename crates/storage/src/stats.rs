//! Figures computed by the database instead of by loading rows: the artifact
//! query (roadmap P2), the workspace figures (P3), the dashboard (P4) and the
//! content version that map and health caches are keyed by (P5).

use super::*;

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

fn push_in<'a, T>(query: &mut QueryBuilder<Sqlite>, column: &str, values: Vec<T>)
where
    T: 'a + sqlx::Encode<'a, Sqlite> + sqlx::Type<Sqlite> + Send,
{
    query.push(" AND ");
    query.push(column);
    query.push(" IN (");
    let mut separated = query.separated(", ");
    for value in values {
        separated.push_bind(value);
    }
    separated.push_unseparated(")");
}

fn push_artifact_filters(query: &mut QueryBuilder<Sqlite>, request: &ArtifactQuery) {
    query.push(" WHERE artifacts.workspace_id = ");
    query.push_bind(&request.workspace_id);
    if !request.text.is_empty() {
        let text = request.text.to_lowercase();
        query.push(" AND (instr(lower(artifacts.title), ");
        query.push_bind(text.clone());
        query.push(") > 0 OR instr(lower(artifacts.path), ");
        query.push_bind(text);
        query.push(") > 0)");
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
                query.push(" AND artifacts.type NOT IN (");
                let mut separated = query.separated(", ");
                for artifact_type in &kind.not_artifact_types {
                    separated.push_bind(artifact_type_to_db(artifact_type));
                }
                separated.push_unseparated(")");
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
fn push_extensions(query: &mut QueryBuilder<Sqlite>, extensions: &[String], negate: bool) {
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
        let mut count = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM artifacts");
        push_artifact_filters(&mut count, request);
        let total = count.build_query_scalar::<i64>().fetch_one(self.reader()).await?;

        let mut rows = QueryBuilder::<Sqlite>::new(
            r#"SELECT artifacts.id, artifacts.workspace_id, artifacts.source_id, sources.name AS source_name,
                 artifacts.type AS artifact_type, artifacts.title, artifacts.path, artifacts.content_hash,
                 artifacts.mime_type, artifacts.language, artifacts.size_bytes, artifacts.created_at,
                 artifacts.updated_at, artifacts.indexed_at
               FROM artifacts JOIN sources ON sources.id = artifacts.source_id"#,
        );
        push_artifact_filters(&mut rows, request);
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
        let page = rows
            .build_query_as::<ArtifactSummaryRow>()
            .fetch_all(self.reader())
            .await?;
        Ok((page.into_iter().map(ArtifactSummary::from).collect(), total))
    }

    /// Counts and sizes by type and language, and how many files were created
    /// and updated since `since` (an RFC 3339 time).
    pub async fn workspace_artifact_stats(&self, workspace_id: &str, since: &str) -> Result<ArtifactStats> {
        let rows = sqlx::query(
            r#"SELECT type,
                 COUNT(*) AS files,
                 COALESCE(SUM(size_bytes), 0) AS bytes,
                 COALESCE(SUM(indexed_at IS NOT NULL), 0) AS indexed,
                 COALESCE(SUM(CASE WHEN indexed_at IS NOT NULL THEN size_bytes ELSE 0 END), 0) AS indexed_bytes,
                 COALESCE(SUM(created_at >= ?2), 0) AS created_since,
                 COALESCE(SUM(updated_at >= ?2), 0) AS updated_since
               FROM artifacts WHERE workspace_id = ?1 GROUP BY type"#,
        )
        .bind(workspace_id)
        .bind(since)
        .fetch_all(self.reader())
        .await?;
        let mut stats = ArtifactStats::default();
        for row in rows {
            stats.indexed += row.get::<i64, _>("indexed");
            stats.total_bytes += row.get::<i64, _>("bytes");
            stats.indexed_bytes += row.get::<i64, _>("indexed_bytes");
            stats.created_since += row.get::<i64, _>("created_since");
            stats.updated_since += row.get::<i64, _>("updated_since");
            stats.by_type.push((
                artifact_type_from_db(&row.get::<String, _>("type")),
                row.get("files"),
                row.get("bytes"),
            ));
        }
        stats.by_language = sqlx::query_as::<_, (String, i64)>(
            r#"SELECT language, COUNT(*) FROM artifacts
               WHERE workspace_id = ?1 AND language IS NOT NULL AND trim(language) != ''
               GROUP BY language"#,
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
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
        let (repositories, in_sync) = sqlx::query_as::<_, (i64, i64)>(
            "SELECT COUNT(*), COALESCE(SUM(status = 'ready'), 0) FROM sources WHERE workspace_id = ?1 AND type = 'git_repo'",
        )
        .bind(workspace_id)
        .fetch_one(self.reader())
        .await?;
        let reviewed_recently = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM artifact_lifecycle WHERE workspace_id = ?1 AND reviewed_at IS NOT NULL AND reviewed_at >= ?2",
        )
        .bind(workspace_id)
        .bind(reviewed_since)
        .fetch_one(self.reader())
        .await?;
        // A repository's own overview is not a file that repeats another.
        let duplicate_files = sqlx::query_scalar::<_, i64>(
            r#"SELECT COALESCE(SUM(copies - 1), 0) FROM (
                 SELECT COUNT(*) AS copies FROM artifacts
                 WHERE workspace_id = ?1 AND type != 'repository'
                 GROUP BY content_hash HAVING COUNT(*) > 1
               )"#,
        )
        .bind(workspace_id)
        .fetch_one(self.reader())
        .await?;
        Ok(WorkspaceReviewFigures {
            repositories,
            repositories_in_sync: in_sync,
            reviewed_recently,
            duplicate_files,
        })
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
        for (table, condition) in [
            ("artifacts", ""),
            ("memory_cards", ""),
            ("workspace_tasks", " AND status IN ('open', 'in_progress')"),
        ] {
            let mut query = QueryBuilder::<Sqlite>::new(format!(
                "SELECT workspace_id, COUNT(*) AS total FROM {table} WHERE workspace_id IN ("
            ));
            let mut separated = query.separated(", ");
            for id in workspace_ids {
                separated.push_bind(id.clone());
            }
            separated.push_unseparated(")");
            query.push(condition);
            query.push(" GROUP BY workspace_id");
            for row in query.build().fetch_all(self.reader()).await? {
                let Some(entry) = by_workspace.get_mut(&row.get::<String, _>("workspace_id")) else {
                    continue;
                };
                let total = row.get::<i64, _>("total");
                match table {
                    "artifacts" => entry.artifacts = total,
                    "memory_cards" => entry.memory_cards = total,
                    _ => entry.active_tasks = total,
                }
            }
        }
        // The bytes of the files, in one more query over the same table.
        let mut sizes = QueryBuilder::<Sqlite>::new(
            "SELECT workspace_id, COALESCE(SUM(size_bytes), 0) AS bytes FROM artifacts WHERE workspace_id IN (",
        );
        let mut separated = sizes.separated(", ");
        for id in workspace_ids {
            separated.push_bind(id.clone());
        }
        separated.push_unseparated(") GROUP BY workspace_id");
        for row in sizes.build().fetch_all(self.reader()).await? {
            if let Some(entry) = by_workspace.get_mut(&row.get::<String, _>("workspace_id")) {
                entry.artifact_bytes = row.get::<i64, _>("bytes");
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
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT workspace_id, substr(created_at, 1, 10) AS day, COUNT(*) AS total, COALESCE(SUM(size_bytes), 0) AS bytes FROM artifacts WHERE workspace_id IN (",
        );
        let mut separated = query.separated(", ");
        for id in workspace_ids {
            separated.push_bind(id.clone());
        }
        separated.push_unseparated(") AND created_at >= ");
        query.push_bind(since_day.to_owned());
        query.push(" GROUP BY workspace_id, day ORDER BY day");
        for row in query.build().fetch_all(self.reader()).await? {
            days.entry(row.get::<String, _>("workspace_id")).or_default().push((
                row.get::<String, _>("day"),
                row.get::<i64, _>("total"),
                row.get::<i64, _>("bytes"),
            ));
        }
        Ok(days)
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
        let mut query = QueryBuilder::<Sqlite>::new(format!(
            "SELECT workspace_id, COUNT(*) AS total FROM {} WHERE workspace_id IN (",
            what.table()
        ));
        let mut separated = query.separated(", ");
        for id in workspace_ids {
            separated.push_bind(id.clone());
        }
        separated.push_unseparated(") GROUP BY workspace_id");
        let mut counts = HashMap::new();
        for row in query.build().fetch_all(self.reader()).await? {
            counts.insert(row.get::<String, _>("workspace_id"), row.get::<i64, _>("total"));
        }
        Ok(counts)
    }

    /// Bytes of evidence a workspace holds: its files' sizes, and the earlier
    /// versions kept of files that were uploaded again.
    pub async fn workspace_stored_bytes(&self, workspace_id: &str) -> Result<i64> {
        Ok(sqlx::query_scalar::<_, i64>(
            r#"
            SELECT (SELECT COALESCE(SUM(size_bytes), 0) FROM artifacts WHERE workspace_id = ?1)
                 + (SELECT COALESCE(SUM(size_bytes), 0) FROM artifact_versions WHERE workspace_id = ?1)
            "#,
        )
        .bind(workspace_id)
        .fetch_one(self.reader())
        .await?)
    }

    /// Workspaces the person owns.
    pub async fn count_owned_workspaces(&self, user_id: &str) -> Result<i64> {
        Ok(sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM workspace_memberships WHERE user_id = ?1 AND role = 'owner'",
        )
        .bind(user_id)
        .fetch_one(self.reader())
        .await?)
    }

    /// Writes a consistent copy of the database to `target`, which must not
    /// exist. Reads and writes carry on while it is made.
    pub async fn snapshot_database(&self, target: &Path) -> Result<()> {
        let target = target.to_str().context("the backup path is not valid text")?.to_owned();
        sqlx::query("VACUUM INTO ?1")
            .bind(target)
            .execute(self.reader())
            .await
            .context("the database snapshot could not be written")?;
        Ok(())
    }

    /// A short text that changes whenever something the knowledge map or
    /// Workspace Health is computed from changes: files and their index,
    /// passages, vectors, memory cards and their links, evidence states,
    /// health decisions and the providers.
    pub async fn workspace_content_version(&self, workspace_id: &str) -> Result<String> {
        let row = sqlx::query(
            r#"SELECT
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') || ':' || COALESCE(MAX(indexed_at), '')
                    || ':' || COALESCE(SUM(index_version), 0)
                    FROM artifacts WHERE workspace_id = ?1) AS files,
                 (SELECT COUNT(*) FROM chunks WHERE workspace_id = ?1) AS passages,
                 (SELECT COUNT(*) FROM chunk_embeddings WHERE workspace_id = ?1) AS vectors,
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM memory_cards WHERE workspace_id = ?1) AS cards,
                 (SELECT COUNT(*) FROM links WHERE workspace_id = ?1) AS links,
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM artifact_lifecycle WHERE workspace_id = ?1) AS states,
                 (SELECT COUNT(*) FROM workspace_health_actions WHERE workspace_id = ?1) AS decisions,
                 (SELECT COUNT(*) || ':' || COALESCE(MAX(updated_at), '') FROM provider_settings WHERE workspace_id = ?1) AS providers,
                 (SELECT COUNT(*) FROM repo_files WHERE removed_at IS NULL AND artifact_id IN
                    (SELECT id FROM artifacts WHERE workspace_id = ?1)) AS repo_files"#,
        )
        .bind(workspace_id)
        .fetch_one(self.reader())
        .await?;
        let mut parts = Vec::new();
        for column in [
            "files",
            "passages",
            "vectors",
            "cards",
            "links",
            "states",
            "decisions",
            "providers",
            "repo_files",
        ] {
            let value = row
                .try_get::<String, _>(column)
                .or_else(|_| row.try_get::<i64, _>(column).map(|number| number.to_string()))?;
            parts.push(value);
        }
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
        let mut query = QueryBuilder::<Sqlite>::new("SELECT 1 FROM artifacts");
        push_artifact_filters(&mut query, &request);
        let sql = query.sql().as_str().to_owned();
        assert!(sql.contains("instr(lower(artifacts.title), ?"));
        assert!(sql.contains("lower(artifacts.language) IN (?"));
        assert!(sql.contains("artifacts.indexed_at IS NOT NULL"));
        assert!(!sql.contains("Markdown"), "values never enter the statement text");
    }
}
