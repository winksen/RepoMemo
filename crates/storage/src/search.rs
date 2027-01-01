use super::*;

/// Adds one stored vector, scaled to length one, to its file's running sum.
fn add_unit_vector(sums: &mut HashMap<String, Vec<f32>>, row: &db::DbRow) -> Result<(), sqlx::Error> {
    let Some(vector) = decode_embedding(&row.get::<Vec<u8>>("vector_blob")?) else {
        return Ok(());
    };
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if norm == 0.0 {
        return Ok(());
    }
    let sum = sums
        .entry(row.get::<String>("artifact_id")?)
        .or_insert_with(|| vec![0.0; vector.len()]);
    if sum.len() != vector.len() {
        return Ok(());
    }
    for (total, value) in sum.iter_mut().zip(&vector) {
        *total += value / norm;
    }
    Ok(())
}

/// Scales each running sum to length one: the file's direction in meaning space.
fn normalise_sums(sums: &mut HashMap<String, Vec<f32>>) {
    for sum in sums.values_mut() {
        let norm = sum.iter().map(|value| value * value).sum::<f32>().sqrt();
        if norm > 0.0 {
            sum.iter_mut().for_each(|value| *value /= norm);
        }
    }
}

/// How many of the nearest a rough index finds are compared with their full vectors.
const COMPARED_EXACTLY: usize = 200;

impl StorageEngine {
    pub async fn list_symbols(&self, artifact_id: &str) -> Result<Vec<Symbol>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT id, artifact_id, workspace_id, kind, name, signature,
                   start_line, end_line, metadata_json
            FROM symbols
            WHERE artifact_id = ?1
            ORDER BY COALESCE(start_line, 2147483647), name
            "#,
            )
            .bind(artifact_id)
            .fetch_all_as::<SymbolRow>()
            .await?;

        Ok(rows.into_iter().map(Symbol::from).collect())
    }

    pub async fn search_symbols(&self, workspace_id: &str, query: &str, limit: i64) -> Result<Vec<SymbolSearchResult>> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        // Every word is in the name or in the comment of the declaration (V0.14.67).
        let backend = self.db.backend();
        let said = dialect::json_text(backend, "symbols.metadata_json", "$.documentation");
        let words: Vec<&str> = query.split_whitespace().take(8).collect();
        let holds = |at: usize| {
            let word = format!("lower(?{at})");
            let name = dialect::position(backend, "lower(symbols.name)", &word);
            let said = dialect::position(backend, &format!("lower(COALESCE({said}, ''))"), &word);
            format!("({name} > 0 OR {said} > 0)")
        };
        let found = (4..4 + words.len()).map(holds).collect::<Vec<_>>().join(" AND ");
        let named = dialect::position(backend, "lower(symbols.name)", "lower(?2)");
        let mut statement = self
            .db
            .read(format!(
                r#"
            SELECT symbols.id, symbols.artifact_id, symbols.workspace_id,
                   symbols.kind, symbols.name, symbols.signature,
                   symbols.start_line, symbols.end_line, symbols.metadata_json,
                   artifacts.title, artifacts.path, artifacts.language,
                   sources.name AS source_name
            FROM symbols
            JOIN artifacts ON artifacts.id = symbols.artifact_id
            JOIN sources ON sources.id = artifacts.source_id
            WHERE symbols.workspace_id = ?1
              AND ({named} > 0 OR ({found}))
            ORDER BY
              CASE WHEN lower(symbols.name) = lower(?2) THEN 0 WHEN {named} > 0 THEN 1 ELSE 2 END,
              length(symbols.name), symbols.name, artifacts.path, symbols.id
            LIMIT ?3
            "#
            ))
            .bind(workspace_id)
            .bind(query)
            .bind(limit.clamp(1, 100));
        for word in &words {
            statement = statement.bind(*word);
        }
        let rows = statement.fetch_all().await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(SymbolSearchResult {
                    symbol: Symbol::from(SymbolRow {
                        id: row.get("id")?,
                        artifact_id: row.get("artifact_id")?,
                        workspace_id: row.get("workspace_id")?,
                        kind: row.get("kind")?,
                        name: row.get("name")?,
                        signature: row.get("signature")?,
                        start_line: row.get("start_line")?,
                        end_line: row.get("end_line")?,
                        metadata_json: row.get("metadata_json")?,
                    }),
                    title: row.get("title")?,
                    path: row.get("path")?,
                    language: row.get("language")?,
                    source_name: row.get("source_name")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    pub async fn list_workspace_chunks(&self, workspace_id: &str) -> Result<Vec<Chunk>> {
        let rows = self
            .db
            .read(
                r#"SELECT id, artifact_id, workspace_id, chunk_index, text, token_count,
               start_line, end_line, heading_path, content_hash, embedding_status, metadata_json
               FROM chunks WHERE workspace_id = ?1 ORDER BY artifact_id, chunk_index"#,
            )
            .bind(workspace_id)
            .fetch_all_as::<ChunkRow>()
            .await?;
        Ok(rows.into_iter().map(Chunk::from).collect())
    }

    pub async fn upsert_embeddings(
        &self,
        workspace_id: &str,
        model: &str,
        embeddings: Vec<(String, Vec<f32>)>,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        for (chunk_id, vector) in &embeddings {
            if vector.is_empty() {
                continue;
            }
            let dimensions = vector.len() as i64;
            let bytes = encode_embedding(vector);
            tx.query(
                r#"INSERT INTO chunk_embeddings (chunk_id, workspace_id, model, dimensions, vector_blob, created_at, updated_at)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
                   ON CONFLICT(chunk_id, model) DO UPDATE SET dimensions = excluded.dimensions,
                     vector_blob = excluded.vector_blob, updated_at = excluded.updated_at"#,
            )
            .bind(chunk_id).bind(workspace_id).bind(model).bind(dimensions).bind(bytes).bind(&now)
            .execute().await?;
            tx.query("UPDATE chunks SET embedding_status = 'ready' WHERE id = ?1")
                .bind(chunk_id)
                .execute()
                .await?;
        }
        // Which files these passages belong to, so derived results redo only those.
        let mut touched = std::collections::HashSet::new();
        for batch in embeddings.chunks(400) {
            let mut query = db::Statement::new("SELECT DISTINCT artifact_id FROM chunks WHERE id IN ");
            query.push_list(batch.iter().map(|(chunk_id, _)| chunk_id));
            for (artifact_id,) in tx.query_statement(query).fetch_all_as::<(String,)>().await? {
                touched.insert(artifact_id);
            }
        }
        tx.commit().await?;
        self.vector_changes
            .touch(workspace_id, touched.iter().map(String::as_str));
        // A search index that exists is brought along, not rebuilt.
        self.vectors.apply(workspace_id, model, &embeddings);
        Ok(())
    }

    /// Nearest chunks to `query` among those embedded with `model`, honouring
    /// the same type, language and source filters as keyword search. Vectors
    /// from another model are skipped: their dimensions and meaning differ.
    ///
    /// The nearest vectors come from the workspace's in-memory index; the
    /// database is asked only about those passages (and the filters). A
    /// workspace too large for the index is scanned in the database instead.
    pub async fn search_chunks_by_embedding(
        &self,
        request: &SearchRequest,
        model: &str,
        query: &[f32],
    ) -> Result<Vec<SearchResult>> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let folders = self.search_folder_scope(request).await?;
        let limit = request.limit.unwrap_or(12).clamp(1, 100) as usize;
        let mut results = match self.vector_index_soon(&request.workspace_id, model).await? {
            vectors::IndexState::Making => Vec::new(),
            vectors::IndexState::Ready(index) => {
                self.search_vector_index(request, &folders, index, query, limit).await?
            }
            vectors::IndexState::None => self.scan_chunks_by_embedding(request, &folders, model, query).await?,
        };
        results.truncate(limit);
        self.attach_commits(&mut results).await?;
        Ok(results)
    }

    /// Takes the nearest vectors from `index`, widening the net until enough
    /// of them pass the request's filters or the index is exhausted.
    pub(crate) async fn search_vector_index(
        &self,
        request: &SearchRequest,
        folders: &[String],
        index: Arc<RwLock<vectors::WorkspaceVectors>>,
        query: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>> {
        let Some(unit) = vectors::normalised(query) else {
            return Ok(Vec::new());
        };
        let unit = Arc::new(unit);
        let (model, rough) = index
            .read()
            .map(|index| (index.model().to_owned(), index.is_rough()))
            .map_err(|_| anyhow::anyhow!("the vector index is unavailable"))?;
        let mut wanted = (limit * 4).max(if rough { COMPARED_EXACTLY } else { 64 });
        loop {
            let nearest = {
                let index = index.clone();
                let unit = unit.clone();
                tokio::task::spawn_blocking(move || {
                    index
                        .read()
                        .map(|index| index.nearest(&unit, wanted))
                        .map_err(|_| anyhow::anyhow!("the vector index is unavailable"))
                })
                .await??
            };
            let exhausted = nearest.len() < wanted;
            let nearest = if rough && !nearest.is_empty() {
                self.compared_exactly(&request.workspace_id, &unit, nearest, &model)
                    .await?
            } else {
                nearest
            };
            let rows = self.passages_of_vectors(request, folders, &nearest).await?;
            if rows.len() >= limit || exhausted {
                return Ok(rows);
            }
            wanted = wanted.saturating_mul(8);
        }
    }

    /// The nearest passages of a rough index in their right order (V0.14.102), by the vectors the database keeps.
    async fn compared_exactly(
        &self,
        workspace_id: &str,
        unit: &[f32],
        mut nearest: Vec<(String, f32)>,
        model: &str,
    ) -> Result<Vec<(String, f32)>> {
        let first = nearest.len().min(COMPARED_EXACTLY);
        let mut query = db::Statement::new("SELECT chunk_id, vector_blob FROM chunk_embeddings WHERE workspace_id = ");
        query.push_bind(workspace_id);
        query.push(" AND model = ");
        query.push_bind(model);
        query.push(" AND chunk_id IN ");
        query.push_list(nearest[..first].iter().map(|(id, _)| id));
        let mut exact: HashMap<String, f32> = HashMap::new();
        for row in self.db.read_statement(query).fetch_all().await? {
            let vector = decode_embedding(&row.get::<Vec<u8>>("vector_blob")?);
            if let Some(vector) = vector.and_then(|vector| vectors::normalised(&vector)) {
                let score = vector.iter().zip(unit).map(|(a, b)| a * b).sum();
                exact.insert(row.get("chunk_id")?, score);
            }
        }
        for (id, score) in &mut nearest[..first] {
            *score = exact.get(id).copied().unwrap_or(*score);
        }
        nearest[..first].sort_by(|left, right| right.1.total_cmp(&left.1));
        Ok(nearest)
    }

    /// The passages among `nearest` that pass the request's filters, in the
    /// order of `nearest`, with their similarity as the score.
    async fn passages_of_vectors(
        &self,
        request: &SearchRequest,
        folders: &[String],
        nearest: &[(String, f32)],
    ) -> Result<Vec<SearchResult>> {
        let mut found: HashMap<String, EmbeddingCandidateRow> = HashMap::new();
        for batch in nearest.chunks(400) {
            let mut builder = db::Statement::new(
                r#"SELECT chunks.id AS chunk_id, chunks.artifact_id, artifacts.title, artifacts.path,
                     artifacts.type AS artifact_type, artifacts.language, chunks.text, chunks.start_line,
                     chunks.end_line, sources.name AS source_name
                   FROM chunks
                   JOIN artifacts ON artifacts.id = chunks.artifact_id
                   JOIN sources ON sources.id = artifacts.source_id
                   WHERE chunks.workspace_id = "#,
            );
            builder.push_bind(&request.workspace_id);
            builder.push(" AND chunks.id IN ");
            builder.push_list(batch.iter().map(|(chunk_id, _)| chunk_id));
            push_search_filters(self.db.backend(), &mut builder, request, folders);
            for row in self
                .db
                .read_statement(builder)
                .fetch_all_as::<EmbeddingCandidateRow>()
                .await?
            {
                found.insert(row.chunk_id.clone(), row);
            }
        }
        Ok(nearest
            .iter()
            .filter_map(|(chunk_id, score)| {
                let row = found.remove(chunk_id)?;
                Some(SearchResult {
                    locator: None,
                    reasons: Vec::new(),
                    copies: Vec::new(),
                    more_in_file: 0,
                    artifact_id: row.artifact_id,
                    chunk_id: row.chunk_id,
                    status: None,
                    title: row.title,
                    path: row.path,
                    artifact_type: artifact_type_from_db(&row.artifact_type),
                    language: row.language,
                    snippet: row.text.chars().take(360).collect(),
                    start_line: row.start_line,
                    end_line: row.end_line,
                    score: f64::from(*score),
                    source_name: row.source_name,
                    match_kind: "semantic".to_owned(),
                    commit: None,
                    last_author: None,
                    last_changed_at: None,
                })
            })
            .collect())
    }

    /// The slow path: decode every vector of the workspace and compare.
    pub(crate) async fn scan_chunks_by_embedding(
        &self,
        request: &SearchRequest,
        folders: &[String],
        model: &str,
        query: &[f32],
    ) -> Result<Vec<SearchResult>> {
        let mut builder = db::Statement::new(
            r#"SELECT chunks.id AS chunk_id, chunks.artifact_id, artifacts.title, artifacts.path,
                 artifacts.type AS artifact_type, artifacts.language, chunks.text, chunks.start_line,
                 chunks.end_line, sources.name AS source_name, chunk_embeddings.vector_blob
               FROM chunk_embeddings JOIN chunks ON chunks.id = chunk_embeddings.chunk_id
               JOIN artifacts ON artifacts.id = chunks.artifact_id JOIN sources ON sources.id = artifacts.source_id
               WHERE chunk_embeddings.workspace_id = "#,
        );
        builder.push_bind(&request.workspace_id);
        builder.push(" AND chunk_embeddings.model = ");
        builder.push_bind(model);
        push_search_filters(self.db.backend(), &mut builder, request, folders);
        let rows = self
            .db
            .read_statement(builder)
            .fetch_all_as::<EmbeddingSearchRow>()
            .await?;
        let mut results = rows
            .into_iter()
            .filter_map(|row| {
                let vector = decode_embedding(&row.vector_blob)?;
                let score = cosine_similarity(query, &vector)?;
                Some(SearchResult {
                    locator: None,
                    reasons: Vec::new(),
                    copies: Vec::new(),
                    more_in_file: 0,
                    artifact_id: row.artifact_id,
                    chunk_id: row.chunk_id,
                    status: None,
                    title: row.title,
                    path: row.path,
                    artifact_type: artifact_type_from_db(&row.artifact_type),
                    language: row.language,
                    snippet: row.text.chars().take(360).collect(),
                    start_line: row.start_line,
                    end_line: row.end_line,
                    score,
                    source_name: row.source_name,
                    match_kind: "semantic".to_owned(),
                    commit: None,
                    last_author: None,
                    last_changed_at: None,
                })
            })
            .collect::<Vec<_>>();
        results.sort_by(|left, right| right.score.total_cmp(&left.score));
        Ok(results)
    }

    /// Full text of the given chunks, keyed by chunk id. Search results carry
    /// short snippets; answers need the whole passage.
    pub async fn chunk_texts(&self, chunk_ids: &[String]) -> Result<HashMap<String, String>> {
        if chunk_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut builder = db::Statement::new(
            "SELECT chunks.id AS id, chunks.text AS text FROM chunks JOIN artifacts ON artifacts.id = chunks.artifact_id WHERE NOT EXISTS (SELECT 1 FROM connector_quarantine WHERE connector_quarantine.source_id = artifacts.source_id) AND chunks.id IN ",
        );
        builder.push_list(chunk_ids);
        let rows = self.db.read_statement(builder).fetch_all_as().await?;
        Ok(rows.into_iter().collect())
    }

    /// The passages that hold a text exactly as it is written, by file and place, at most `limit` (V0.14.14).
    // shortcut: reads every passage of the workspace, add a trigram index when the figures of V0.14.20 ask for it.
    pub async fn chunks_holding(&self, workspace_id: &str, text: &str, limit: i64) -> Result<Vec<Chunk>> {
        let find = match self.db.backend() {
            dialect::Backend::Sqlite => "instr",
            dialect::Backend::Postgres => "strpos",
        };
        let rows = self
            .db
            .read(format!(
                r#"SELECT chunks.id, chunks.artifact_id, chunks.workspace_id, chunks.chunk_index, chunks.text, chunks.token_count,
                          chunks.start_line, chunks.end_line, chunks.heading_path, chunks.content_hash, chunks.embedding_status,
                          chunks.metadata_json
                   FROM chunks JOIN artifacts ON artifacts.id = chunks.artifact_id
                   WHERE chunks.workspace_id = ?1 AND {find}(chunks.text, ?2) > 0
                   ORDER BY artifacts.path, artifacts.id, chunks.chunk_index LIMIT ?3"#
            ))
            .bind(workspace_id)
            .bind(text)
            .bind(limit)
            .fetch_all_as::<ChunkRow>()
            .await?;
        Ok(rows.into_iter().map(Chunk::from).collect())
    }

    /// Where each of these passages is in its file, for the ones that have a place (V0.11.281). Recognised text says so (V0.14.24).
    pub async fn chunk_locators(&self, chunk_ids: &[String]) -> Result<HashMap<String, String>> {
        if chunk_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut builder = db::Statement::new(
            "SELECT id, heading_path, metadata_json FROM chunks WHERE heading_path IS NOT NULL AND heading_path <> '' AND id IN ",
        );
        builder.push_list(chunk_ids);
        let rows: Vec<(String, String, String)> = self.db.read_statement(builder).fetch_all_as().await?;
        let place = |(id, place, metadata): (String, String, String)| {
            let metadata = serde_json::from_str(&metadata).unwrap_or_default();
            (id, repomemo_domain::place_read(&place, &metadata))
        };
        Ok(rows.into_iter().map(place).collect())
    }

    /// When each of these files last changed (V0.11.277).
    pub async fn artifact_changed_dates(&self, artifact_ids: &[String]) -> Result<HashMap<String, String>> {
        if artifact_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut builder = db::Statement::new("SELECT id, updated_at FROM artifacts WHERE id IN ");
        builder.push_list(artifact_ids);
        let rows = self.db.read_statement(builder).fetch_all_as().await?;
        Ok(rows.into_iter().collect())
    }

    /// The next chunks that have no embedding from `model`, either because
    /// they are new or because the workspace switched embedding models. The files of `left_out` are not among them.
    pub async fn chunks_missing_embeddings(
        &self,
        workspace_id: &str,
        model: &str,
        limit: i64,
        left_out: &std::collections::HashSet<String>,
    ) -> Result<Vec<EmbeddingCandidate>> {
        let left_out = serde_json::to_string(left_out)?;
        let rows = self
            .db
            .read(format!(
                r#"SELECT chunks.id AS chunk_id, artifacts.title, artifacts.path, artifacts.type AS artifact_type,
                 chunks.heading_path, chunks.text
               FROM chunks JOIN artifacts ON artifacts.id = chunks.artifact_id
               LEFT JOIN chunk_embeddings
                 ON chunk_embeddings.chunk_id = chunks.id AND chunk_embeddings.model = ?2
               WHERE chunks.workspace_id = ?1
                 AND chunk_embeddings.chunk_id IS NULL
                 AND chunks.artifact_id NOT IN (SELECT value FROM {})
               ORDER BY chunks.artifact_id, chunks.chunk_index
               LIMIT ?3"#,
                dialect::json_items(self.db.backend(), "?4", "$")
            ))
            .bind(workspace_id)
            .bind(model)
            .bind(limit)
            .bind(left_out)
            .fetch_all_as::<EmbeddingCandidate>()
            .await?;
        Ok(rows)
    }

    /// Passage count per artifact, and how many of those have a vector from
    /// `model` (zero for every artifact when `model` is `None`).
    pub async fn chunk_counts_by_artifact(
        &self,
        workspace_id: &str,
        model: Option<&str>,
    ) -> Result<HashMap<String, (i64, i64)>> {
        let rows = self
            .db
            .read(
                r#"SELECT chunks.artifact_id,
                 COUNT(*) AS passages,
                 COUNT(chunk_embeddings.chunk_id) AS embedded
               FROM chunks
               LEFT JOIN chunk_embeddings
                 ON chunk_embeddings.chunk_id = chunks.id AND chunk_embeddings.model = ?2
               WHERE chunks.workspace_id = ?1
               GROUP BY chunks.artifact_id"#,
            )
            .bind(workspace_id)
            .bind(model.unwrap_or(""))
            .fetch_all_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(artifact_id, passages, embedded): (String, i64, i64)| (artifact_id, (passages, embedded)))
            .collect())
    }

    /// `chunk_counts_by_artifact` for the named files only.
    pub async fn chunk_counts_for_artifacts(
        &self,
        model: Option<&str>,
        artifact_ids: &[String],
    ) -> Result<HashMap<String, (i64, i64)>> {
        let mut counts = HashMap::new();
        for batch in artifact_ids.chunks(400) {
            let mut query = db::Statement::new(
                "SELECT chunks.artifact_id, COUNT(*) AS passages, COUNT(chunk_embeddings.chunk_id) AS embedded \
                 FROM chunks LEFT JOIN chunk_embeddings \
                   ON chunk_embeddings.chunk_id = chunks.id AND chunk_embeddings.model = ",
            );
            query.push_bind(model.unwrap_or(""));
            // Driven by the files' own passages (an index on `artifact_id`), not by the workspace.
            query.push(" WHERE chunks.artifact_id IN ");
            query.push_list(batch);
            query.push(" GROUP BY chunks.artifact_id");
            for row in self.db.read_statement(query).fetch_all().await? {
                counts.insert(
                    row.get::<String>("artifact_id")?,
                    (row.get::<i64>("passages")?, row.get::<i64>("embedded")?),
                );
            }
        }
        Ok(counts)
    }

    /// `artifact_embedding_centroids` for the named files only.
    pub async fn artifact_embedding_centroids_for(
        &self,
        model: &str,
        artifact_ids: &[String],
    ) -> Result<HashMap<String, Vec<f32>>> {
        let mut sums: HashMap<String, Vec<f32>> = HashMap::new();
        for batch in artifact_ids.chunks(200) {
            // Driven by the files' own passages, then one lookup of each vector by its id.
            let mut query = db::Statement::new(
                "SELECT chunks.artifact_id, chunk_embeddings.vector_blob \
                 FROM chunks JOIN chunk_embeddings ON chunk_embeddings.chunk_id = chunks.id \
                 WHERE chunk_embeddings.model = ",
            );
            query.push_bind(model);
            query.push(" AND chunks.artifact_id IN ");
            query.push_list(batch);
            for row in self.db.read_statement(query).fetch_all().await? {
                add_unit_vector(&mut sums, &row)?;
            }
        }
        normalise_sums(&mut sums);
        Ok(sums)
    }

    /// The average direction of each artifact's passage vectors from `model`
    /// (unit-normalised), which places a whole file in meaning space.
    pub async fn artifact_embedding_centroids(
        &self,
        workspace_id: &str,
        model: &str,
    ) -> Result<HashMap<String, Vec<f32>>> {
        let rows = self
            .db
            .read(
                r#"SELECT chunks.artifact_id, chunk_embeddings.vector_blob
               FROM chunk_embeddings JOIN chunks ON chunks.id = chunk_embeddings.chunk_id
               WHERE chunk_embeddings.workspace_id = ?1 AND chunk_embeddings.model = ?2"#,
            )
            .bind(workspace_id)
            .bind(model)
            .fetch_all()
            .await?;
        let mut sums: HashMap<String, Vec<f32>> = HashMap::new();
        for row in &rows {
            add_unit_vector(&mut sums, row)?;
        }
        normalise_sums(&mut sums);
        Ok(sums)
    }

    /// `(card id, card title, artifact id)` for every file a memory card
    /// cites, directly or through one of the file's passages.
    pub async fn memory_card_artifact_links(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        let rows = self
            .db
            .read(
                r#"SELECT DISTINCT memory_cards.id AS card_id, memory_cards.title,
                 COALESCE(chunks.artifact_id, links.to_id) AS artifact_id
               FROM links
               JOIN memory_cards ON memory_cards.id = links.from_id
               LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
               WHERE links.workspace_id = ?1 AND links.from_type = 'memory_card'
                 AND (links.to_type = 'artifact' OR chunks.id IS NOT NULL)"#,
            )
            .bind(workspace_id)
            .fetch_all_as()
            .await?;
        Ok(rows)
    }

    /// `(embedded with model, all chunks)` for a workspace.
    pub async fn embedding_coverage(&self, workspace_id: &str, model: &str) -> Result<(i64, i64)> {
        let row = self
            .db
            .read(
                r#"SELECT
                 (SELECT COUNT(*) FROM chunk_embeddings WHERE workspace_id = ?1 AND model = ?2) AS embedded,
                 (SELECT COUNT(*) FROM chunks WHERE workspace_id = ?1) AS total"#,
            )
            .bind(workspace_id)
            .bind(model)
            .fetch_one()
            .await?;
        Ok((row.get("embedded")?, row.get("total")?))
    }

    /// Vectors of `model` written in the last minutes.
    pub async fn vectors_written_in(&self, workspace_id: &str, model: &str, minutes: i64) -> Result<i64> {
        let since = (Utc::now() - chrono::Duration::minutes(minutes)).to_rfc3339();
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM chunk_embeddings WHERE workspace_id = ?1 AND model = ?2 AND updated_at >= ?3")
            .bind(workspace_id)
            .bind(model)
            .bind(since)
            .scalar::<i64>()
            .await?)
    }

    /// Every passage has a vector of `model`: those of the model before it go (V0.14.82).
    pub async fn drop_other_vectors(&self, workspace_id: &str, model: &str) -> Result<()> {
        self.db
            .write("DELETE FROM chunk_embeddings WHERE workspace_id = ?1 AND model != ?2")
            .bind(workspace_id)
            .bind(model)
            .execute()
            .await?;
        Ok(())
    }

    /// Forgets every stored vector of a workspace, whatever model made it, so
    /// the next embedding pass makes them all again. Returns how many were
    /// removed. Keyword search is unaffected; meaning search has nothing to
    /// look at until the pass has run.
    pub async fn clear_workspace_embeddings(&self, workspace_id: &str) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM memory_card_embeddings WHERE workspace_id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        let removed = tx
            .query("DELETE FROM chunk_embeddings WHERE workspace_id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        tx.query("UPDATE chunks SET embedding_status = 'not_configured' WHERE workspace_id = ?1 AND embedding_status != 'not_configured'")
            .bind(workspace_id)
            .execute()
            .await?;
        tx.commit().await?;
        self.vectors.forget(workspace_id);
        self.vector_changes.touch_everything(workspace_id);
        Ok(removed)
    }

    /// How many passages a workspace has, and their characters together (V0.13.80).
    pub async fn passages_size(&self, workspace_id: &str) -> Result<(i64, i64)> {
        let row = self
            .db
            .read("SELECT COUNT(*) AS passages, CAST(COALESCE(SUM(LENGTH(text)), 0) AS BIGINT) AS characters FROM chunks WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_one()
            .await?;
        Ok((row.get("passages")?, row.get("characters")?))
    }

    pub async fn embedding_count(&self, workspace_id: &str) -> Result<i64> {
        let row = self
            .db
            .read("SELECT COUNT(*) AS count FROM chunk_embeddings WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_one()
            .await?;
        Ok(row.get("count")?)
    }

    /// `(artifact id, symbol name)` for every indexed symbol in a workspace.
    pub async fn workspace_symbol_names(&self, workspace_id: &str) -> Result<Vec<(String, String)>> {
        let rows = self
            .db
            .read("SELECT DISTINCT artifact_id, name FROM symbols WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_all_as()
            .await?;
        Ok(rows)
    }

    /// Passages matching a full-text query, with their whole text so the
    /// caller can confirm an exact mention.
    pub async fn chunks_matching(&self, workspace_id: &str, fts_query: &str, limit: i64) -> Result<Vec<ChunkMention>> {
        // A mention is looked for in what the passage says, not in its file's name.
        let (from, words) = match self.db.backend() {
            dialect::Backend::Sqlite => (
                "chunks_fts JOIN chunks ON chunks.rowid = chunks_fts.rowid WHERE chunks_fts MATCH ?1",
                format!("{{text heading_path}} : ({fts_query})"),
            ),
            dialect::Backend::Postgres => (
                "chunks WHERE chunks.words @@ to_tsquery('repomemo', ?1)",
                dialect::word_query(fts_query, "AD"),
            ),
        };
        let rows = self
            .db
            .read(format!(
                "SELECT chunks.id, chunks.artifact_id, chunks.text, chunks.start_line, chunks.end_line FROM {from} \
                 AND chunks.workspace_id = ?2 ORDER BY chunks.artifact_id, chunks.chunk_index LIMIT ?3"
            ))
            .bind(words)
            .bind(workspace_id)
            .bind(limit)
            .fetch_all()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                Ok(ChunkMention {
                    chunk_id: row.get("id")?,
                    artifact_id: row.get("artifact_id")?,
                    text: row.get("text")?,
                    start_line: row.get("start_line")?,
                    end_line: row.get("end_line")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// Which of these passages a keyword query finds.
    pub async fn passages_holding(
        &self,
        chunk_ids: &[&String],
        fts_query: &str,
    ) -> Result<std::collections::HashSet<String>> {
        let mut query = db::Statement::new(match self.db.backend() {
            dialect::Backend::Sqlite => {
                "SELECT chunks.id FROM chunks_fts JOIN chunks ON chunks.rowid = chunks_fts.rowid \
                 WHERE chunks_fts MATCH ?1 AND chunks.id IN "
            }
            dialect::Backend::Postgres => {
                "SELECT chunks.id FROM chunks WHERE chunks.words @@ to_tsquery('repomemo', ?1) AND chunks.id IN "
            }
        });
        query.value(self.db.words(fts_query));
        query.push_list(chunk_ids.iter().copied());
        let rows = self.db.read_statement(query).fetch_all_as::<(String,)>().await?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    /// The folder a search is limited to and every folder below it.
    async fn search_folder_scope(&self, request: &SearchRequest) -> Result<Vec<String>> {
        match request.folder_id.as_deref().filter(|id| !id.is_empty()) {
            Some(folder_id) => Ok(self.folder_subtree(folder_id).await?.0),
            None => Ok(Vec::new()),
        }
    }

    pub async fn search_chunks(&self, request: &SearchRequest, fts_query: &str) -> Result<Vec<SearchResult>> {
        let folders = self.search_folder_scope(request).await?;
        let backend = self.db.backend();
        // A match in a heading counts most, then one in the file's title or path, then one in the text; both databases score by the
        // same formula (see `ranking.rs`).
        let shown = |snippet: &str, score: &str| {
            format!(
                "SELECT artifacts.id AS artifact_id, chunks.id AS chunk_id, artifacts.title, artifacts.path, \
                 artifacts.type AS artifact_type, artifacts.language, {snippet} AS snippet, chunks.start_line, \
                 chunks.end_line, {score} AS score, sources.name AS source_name "
            )
        };
        let joined =
            "JOIN artifacts ON artifacts.id = chunks.artifact_id JOIN sources ON sources.id = artifacts.source_id";
        let words = self.db.words(fts_query);
        let mut query = match backend {
            dialect::Backend::Sqlite => {
                let mut query = db::Statement::new(shown(
                    "snippet(chunks_fts, 0, '<mark>', '</mark>', ' ... ', 24)",
                    "-bm25(chunks_fts, 1.0, 2.0, 1.2)",
                ));
                query.push(format!(
                    "FROM chunks_fts JOIN chunks ON chunks.rowid = chunks_fts.rowid AND chunks_fts MATCH ?1 {joined} \
                     WHERE chunks.workspace_id = "
                ));
                query.value(words);
                query.push_bind(&request.workspace_id);
                push_search_filters(backend, &mut query, request, &folders);
                query
            }
            dialect::Backend::Postgres if words.is_empty() => return Ok(Vec::new()),
            dialect::Backend::Postgres => {
                let mut query = self
                    .ranked_passages(&request.workspace_id, &words, |query| {
                        push_search_filters(backend, query, request, &folders)
                    })
                    .await?;
                query.push(shown(
                    "ts_headline('repomemo', chunks.text, to_tsquery('repomemo', ?1), \
                     'StartSel=<mark>, StopSel=</mark>, MaxWords=24, MinWords=12, MaxFragments=1, ShortWord=0')",
                    "CAST(found.score AS DOUBLE PRECISION)",
                ));
                query.push(format!("FROM found JOIN chunks ON chunks.id = found.id {joined}"));
                query
            }
        };
        query.push(" ORDER BY score DESC, artifacts.path ASC, chunks.chunk_index ASC LIMIT ");
        query.push_bind(request.limit.unwrap_or(40).clamp(1, 100));

        let rows = self.db.read_statement(query).fetch_all_as::<SearchResultRow>().await?;

        let mut results = rows.into_iter().map(SearchResult::from).collect::<Vec<_>>();
        self.attach_commits(&mut results).await?;
        Ok(results)
    }

    /// Fills in the commit of results that come from a repository file, so a
    /// reader knows which version of the code a passage is from.
    async fn attach_commits(&self, results: &mut [SearchResult]) -> Result<()> {
        if results.is_empty() {
            return Ok(());
        }
        let mut lifecycle_query =
            db::Statement::new("SELECT artifact_id, status FROM artifact_lifecycle WHERE artifact_id IN ");
        lifecycle_query.push_list(results.iter().map(|result| &result.artifact_id));
        let statuses = self
            .db
            .read_statement(lifecycle_query)
            .fetch_all_as::<(String, String)>()
            .await?
            .into_iter()
            .collect::<HashMap<_, _>>();
        let mut query = db::Statement::new(
            "SELECT artifact_id, commit_sha, last_author, last_authored_at FROM repo_files WHERE removed_at IS NULL AND commit_sha <> '' AND artifact_id IN "
        );
        query.push_list(results.iter().map(|result| &result.artifact_id));
        let commits = self
            .db
            .read_statement(query)
            .fetch_all_as::<(String, String, Option<String>, Option<String>)>()
            .await?
            .into_iter()
            .map(|(artifact_id, commit, author, at)| (artifact_id, (commit, author, at)))
            .collect::<HashMap<_, _>>();
        for result in results.iter_mut() {
            result.status = Some(
                statuses
                    .get(&result.artifact_id)
                    .cloned()
                    .unwrap_or_else(|| "active".to_owned()),
            );
            if let Some((commit, author, at)) = commits.get(&result.artifact_id) {
                result.commit = Some(commit.clone());
                result.last_author = author.clone();
                result.last_changed_at = at.clone();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::tests_postgres::{add_passage, on_both, person_workspace_file};

    use super::*;

    fn asked(workspace: &str) -> SearchRequest {
        SearchRequest {
            workspace_id: workspace.to_owned(),
            ..Default::default()
        }
    }

    on_both! {
        async fn a_text_is_found_as_it_is_written(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "errors.md").await;
            add_passage(storage, &workspace, &file, "Errors", "100% of E-1042/b, see [A_b]").await;
            for (text, times) in [("E-1042/b", 1), ("e-1042/b", 0), ("100% of", 1), ("[A_b]", 1), ("A%b", 0)] {
                let found = storage.chunks_holding(&workspace, text, 9).await.unwrap();
                assert_eq!(found.len(), times, "{text}");
            }
            assert!(storage.chunks_holding("another", "E-1042/b", 9).await.unwrap().is_empty());
        }
    }

    on_both! {
        async fn a_passage_is_found_by_its_words(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            let notes = crate::tests_postgres::add_file(storage, &workspace, "notes.md").await;
            add_passage(storage, &workspace, &file, "Retry policy", "The user.service waits and tries again.").await;
            add_passage(storage, &workspace, &notes, "Other", "A retry policy is mentioned here, for the multi-tenant plan.").await;
            let request = asked(&workspace);
            let found = storage.search_chunks(&request, "\"retry\"* AND \"poli\"*").await.unwrap();
            // The heading counts more than the text.
            assert_eq!(found.iter().map(|hit| hit.artifact_id.as_str()).collect::<Vec<_>>(), [&file, &notes]);
            assert!(found[0].score > found[1].score);
            assert_eq!(storage.search_chunks(&request, "\"user service\"*").await.unwrap().len(), 1);
            assert_eq!(storage.search_chunks(&request, "\"tenant multi\"*").await.unwrap().len(), 0);
            assert_eq!(storage.search_chunks(&request, "\"waits\"* OR \"tenant\"*").await.unwrap().len(), 2);
            let filtered = SearchRequest { author: Some("Ana".into()), document_after: Some("2026".into()), ..asked(&workspace) };
            assert!(storage.search_chunks(&filtered, "\"retry\"*").await.unwrap().is_empty());
            let chosen = SearchRequest { artifact_ids: vec![notes.clone()], ..asked(&workspace) };
            let only = storage.search_chunks(&chosen, "\"retry\"*").await.unwrap();
            assert_eq!(only.iter().map(|hit| &hit.artifact_id).collect::<Vec<_>>(), [&notes]);
            let named = SearchRequest { name: Some("NOTES".into()), ..asked(&workspace) };
            assert_eq!(storage.search_chunks(&named, "\"retry\"*").await.unwrap().len(), 1);
            for has in ["comments", "tasks", "cards"] {
                let having = SearchRequest { has: Some(has.into()), ..asked(&workspace) };
                assert!(storage.search_chunks(&having, "\"retry\"*").await.unwrap().is_empty(), "{has}");
            }
            assert_eq!(storage.chunks_matching(&workspace, "\"retry policy\"", 9).await.unwrap().len(), 2);
            assert_eq!(storage.search_symbols(&workspace, "RETRIEVE", 9).await.unwrap().len(), 2);
            assert!(storage.search_symbols(&workspace, "retrieve elsewhere", 9).await.unwrap().is_empty());

            storage.create_memory_card(&workspace, "Backoff", "Wait before trying again.", "user", None, &[]).await.unwrap();
            let cited = repomemo_domain::Citation {
                artifact_id: notes.clone(),
                chunk_id: None,
                title: "notes.md".into(),
                path: "notes.md".into(),
                start_line: None,
                end_line: None,
                confidence: None,
                commit: None,
                last_author: None,
                last_changed_at: None,
                locator: None,
            };
            storage.create_memory_card(&workspace, "Cited", "What the notes say.", "user", None, &[cited]).await.unwrap();
            let having = SearchRequest { has: Some("cards".into()), ..asked(&workspace) };
            let found = storage.search_chunks(&having, "\"retry\"*").await.unwrap();
            assert_eq!(found.iter().map(|hit| &hit.artifact_id).collect::<Vec<_>>(), [&notes]);
            assert_eq!(storage.search_memory_cards(&workspace, "backoff wait").await.unwrap().len(), 1);
            assert!(storage.search_memory_cards(&workspace, "backoff never").await.unwrap().is_empty());
        }
    }

    on_both! {
        async fn a_rare_word_counts_more_than_a_common_one(storage) {
            let (_, workspace, _) = person_workspace_file(storage, "first.md").await;
            for at in 0..12 {
                let file = crate::tests_postgres::add_file(storage, &workspace, &format!("api-{at}.md")).await;
                add_passage(storage, &workspace, &file, "API", "The API answers. Each API call names the API version of the API.").await;
            }
            let file = crate::tests_postgres::add_file(storage, &workspace, "invoices.md").await;
            add_passage(storage, &workspace, &file, "Invoices", "Billing runs each month and is read through the API.").await;
            let found = storage.search_chunks(&asked(&workspace), "\"api\"* OR \"billing\"*").await.unwrap();
            assert_eq!((found.len(), &found[0].artifact_id), (13, &file));
        }
    }

    on_both! {
        async fn a_snippet_marks_the_words_that_matched(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Waiting", "The service waits and tries again.").await;
            let found = storage.search_chunks(&asked(&workspace), "\"service\"* AND \"tri\"*").await.unwrap();
            // PostgreSQL leaves out the full stop at the end.
            let snippet = found[0].snippet.trim_end_matches('.');
            assert_eq!(snippet, "The <mark>service</mark> waits and <mark>tries</mark> again");
        }
    }

    on_both! {
        async fn accents_do_not_matter(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Postuler", "Envoyez votre résumé avant lundi.").await;
            for typed in ["\"resume\"*", "\"résumé\"*"] {
                let found = storage.search_chunks(&asked(&workspace), typed).await.unwrap();
                assert!(found[0].snippet.contains("<mark>résumé</mark>"), "{typed}");
            }
        }
    }

    /// Heading and text of the passages of the comparison, one file each.
    const PASSAGES: [(&str, &str); 12] = [
        (
            "Retry policy",
            "A failed delivery is tried again after one minute, then five, then an hour.",
        ),
        (
            "Deliveries",
            "Each delivery is signed. A delivery that keeps failing is given up after a day.",
        ),
        (
            "Backups",
            "The server makes a backup every night and keeps the last seven.",
        ),
        (
            "Restore a backup",
            "Choose a backup, name the environment, and wait for the check to finish.",
        ),
        (
            "Signing in",
            "A person signs in with an address and a password, or with the company's identity provider.",
        ),
        (
            "Two-step sign-in",
            "A code from an authenticator application is asked for after the password.",
        ),
        (
            "Sauvegardes",
            "La sauvegarde est chiffrée avec la clé que l'opérateur a donnée.",
        ),
        (
            "Search",
            "The words of a question are looked up in headings, paths and text, and the heading counts most.",
        ),
        (
            "user.service",
            "The user.service unit starts the server and restarts it when it fails.",
        ),
        (
            "Limits",
            "An upload holds ten megabytes. A larger upload is refused before it is read.",
        ),
        (
            "Roles",
            "An owner, an administrator, an editor and a viewer. A viewer cannot upload.",
        ),
        (
            "Password rules",
            "A password has twelve characters or more and is not one of the common ones.",
        ),
    ];

    /// Runs where `REPOMEMO_TEST_DATABASE_URL` names a database, as CI does.
    #[tokio::test]
    async fn postgres_finds_what_sqlite_finds() {
        let Some(pg) = crate::tests_postgres::postgres_engine().await else {
            return;
        };
        let (sqlite, dir) = crate::tests_postgres::sqlite_engine().await;
        let queries = [
            "\"retry\"*",
            "\"deliver\"*",
            "\"backup\"* AND \"server\"*",
            "\"restore\"* OR \"backup\"*",
            "\"password\"*",
            "\"sign\"*",
            "\"chiffree\"*",
            "\"sauvegarde\"*",
            "\"user service\"*",
            "\"upload\"*",
            "\"viewer\"* AND \"upload\"*",
            "\"heading\"* OR \"paths\"*",
            "\"fail\"* OR \"restart\"*",
            "\"code\"* AND \"password\"*",
            "\"nothing\"* AND \"here\"*",
        ];
        let mut found = Vec::new();
        for storage in [&sqlite, &pg.engine] {
            let (_, workspace, _) = person_workspace_file(storage, "first.md").await;
            for (at, (heading, text)) in PASSAGES.iter().enumerate() {
                let file = crate::tests_postgres::add_file(storage, &workspace, &format!("file-{at}.md")).await;
                add_passage(storage, &workspace, &file, heading, text).await;
            }
            let mut answers = Vec::new();
            for query in queries {
                let hits = storage.search_chunks(&asked(&workspace), query).await.unwrap();
                answers.push(hits.into_iter().map(|hit| hit.title).collect::<Vec<_>>());
            }
            found.push(answers);
        }
        sqlite.close().await;
        let _ = std::fs::remove_dir_all(dir);
        pg.finish().await;

        for ((query, on_sqlite), on_postgres) in queries.iter().zip(&found[0]).zip(&found[1]) {
            // Two passages of nearly the same score may change places: PostgreSQL measures a passage by its different words.
            let set = |titles: &[String]| titles.iter().cloned().collect::<std::collections::BTreeSet<_>>();
            assert_eq!(set(on_sqlite), set(on_postgres), "{query}");
            assert_eq!(on_sqlite.first(), on_postgres.first(), "{query}");
        }
    }
}
