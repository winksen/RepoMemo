use super::*;

/// What was typed as a query of the card index: every word, each as the start of one. Nothing when there is no word.
fn card_query(typed: &str) -> Option<String> {
    let words = typed
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{word}\"*"))
        .collect::<Vec<_>>();
    (!words.is_empty()).then(|| words.join(" "))
}

/// The cards of workspace `?1` that match the keyword query `?2` (as `Db::words` gives it): `card_id` and `score`, highest first
/// best. A word in the title counts most.
///
/// shortcut: PostgreSQL reads the words of every card of the workspace; give the cards a stored `tsvector` when that is slow.
pub(crate) fn found_cards(backend: dialect::Backend) -> &'static str {
    match backend {
        dialect::Backend::Sqlite => {
            "SELECT card_id, -bm25(memory_cards_fts, 4.0, 1.0, 1.0) AS score FROM memory_cards_fts \
             WHERE memory_cards_fts MATCH ?2 AND workspace_id = ?1"
        }
        dialect::Backend::Postgres => {
            "SELECT card_id, ts_rank('{0.25, 0.25, 0.25, 1.0}', words, to_tsquery('repomemo', ?2), 1) AS score FROM ( \
             SELECT memory_cards.id AS card_id, \
             setweight(to_tsvector('repomemo', repomemo_spaced(memory_cards.title)), 'A') \
             || to_tsvector('repomemo', repomemo_spaced(memory_cards.body_markdown)) \
             || to_tsvector('repomemo', repomemo_spaced(COALESCE((SELECT string_agg(artifacts.title, ' ') FROM links \
             LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id \
             JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END \
             WHERE links.from_type = 'memory_card' AND links.from_id = memory_cards.id), ''))) AS words \
             FROM memory_cards WHERE memory_cards.workspace_id = ?1) AS cards WHERE words @@ to_tsquery('repomemo', ?2)"
        }
    }
}

impl StorageEngine {
    pub async fn create_memory_card(
        &self,
        workspace_id: &str,
        title: &str,
        body_markdown: &str,
        source: &str,
        confidence: Option<f64>,
        citations: &[Citation],
    ) -> Result<MemoryCard> {
        self.create_memory_card_by(workspace_id, title, body_markdown, source, confidence, citations, None)
            .await
    }

    /// Like `create_memory_card`, crediting revision 1 to `author` when it is written.
    #[expect(
        clippy::too_many_arguments,
        reason = "CPLX-4: the columns of the row and who writes it"
    )]
    pub async fn create_memory_card_by(
        &self,
        workspace_id: &str,
        title: &str,
        body_markdown: &str,
        source: &str,
        confidence: Option<f64>,
        citations: &[Citation],
        author: Option<&str>,
    ) -> Result<MemoryCard> {
        for citation in citations {
            self.validate_memory_evidence(workspace_id, citation).await?;
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        tx.query(
            r#"
            INSERT INTO memory_cards (
              id, workspace_id, title, body_markdown, source, confidence,
              created_at, updated_at, metadata_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, '{}')
            "#,
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(title.trim())
        .bind(body_markdown.trim())
        .bind(source.trim())
        .bind(confidence)
        .bind(&now)
        .bind(&now)
        .execute()
        .await?;

        for citation in citations {
            insert_citation_link(&mut tx, workspace_id, &id, citation, &now).await?;
        }
        crate::memory_revisions::snapshot_memory_card(&mut tx, &id, None, None, author).await?;
        tx.commit().await?;

        self.get_memory_card(&id).await.map(|detail| detail.card)
    }

    pub async fn update_memory_card(
        &self,
        card_id: &str,
        title: &str,
        body_markdown: &str,
        source: &str,
        confidence: Option<f64>,
        citations: Option<&[Citation]>,
    ) -> Result<MemoryCard> {
        self.update_memory_card_expecting(card_id, title, body_markdown, source, confidence, citations, None)
            .await
    }

    /// Like `update_memory_card`, but refuses with a conflict when `expected_revision` is given and the card's newest
    /// revision is another one. The check and the write share one transaction.
    #[expect(
        clippy::too_many_arguments,
        reason = "CPLX-4: the columns of the row and who writes it"
    )]
    pub async fn update_memory_card_expecting(
        &self,
        card_id: &str,
        title: &str,
        body_markdown: &str,
        source: &str,
        confidence: Option<f64>,
        citations: Option<&[Citation]>,
        expected_revision: Option<i64>,
    ) -> Result<MemoryCard> {
        self.update_memory_card_by(
            card_id,
            title,
            body_markdown,
            source,
            confidence,
            citations,
            expected_revision,
            None,
        )
        .await
    }

    /// Like `update_memory_card_expecting`, crediting the new revision to `author` in the same transaction.
    #[expect(
        clippy::too_many_arguments,
        reason = "CPLX-4: the columns of the row and who writes it"
    )]
    pub async fn update_memory_card_by(
        &self,
        card_id: &str,
        title: &str,
        body_markdown: &str,
        source: &str,
        confidence: Option<f64>,
        citations: Option<&[Citation]>,
        expected_revision: Option<i64>,
        author: Option<&str>,
    ) -> Result<MemoryCard> {
        let now = Utc::now().to_rfc3339();
        // New citations are checked before anything changes, against the
        // card's own workspace.
        let workspace_id = match citations {
            Some(citations) => {
                let workspace_id = self.get_memory_card(card_id).await?.card.workspace_id;
                for citation in citations {
                    self.validate_memory_evidence(&workspace_id, citation).await?;
                }
                Some(workspace_id)
            }
            None => None,
        };
        let mut tx = self.db.begin().await?;
        tx.lock("memory_cards", card_id).await?;
        if let Some(expected) = expected_revision {
            let newest = tx
                .query("SELECT COALESCE(MAX(revision), 0) FROM memory_card_revisions WHERE card_id = ?1")
                .bind(card_id)
                .scalar::<i64>()
                .await?;
            if newest != expected {
                repomemo_domain::bail_conflict!(
                    "This card was saved again (revision {newest}) while you were editing revision {expected}. Your text was not saved."
                );
            }
        }
        // A card made before revisions were kept (an import, say) gets its present state recorded first, so the edit
        // below is not its only revision.
        let kept = tx
            .query("SELECT COUNT(*) FROM memory_card_revisions WHERE card_id = ?1")
            .bind(card_id)
            .scalar::<i64>()
            .await?;
        if kept == 0 {
            crate::memory_revisions::snapshot_memory_card(&mut tx, card_id, None, None, None).await?;
        }
        let changed = tx
            .query(
                r#"
            UPDATE memory_cards
            SET title = ?1, body_markdown = ?2, source = ?3, confidence = ?4, updated_at = ?5
            WHERE id = ?6
            "#,
            )
            .bind(title.trim())
            .bind(body_markdown.trim())
            .bind(source.trim())
            .bind(confidence)
            .bind(&now)
            .bind(card_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Memory card was not found.");
        }
        if let (Some(citations), Some(workspace_id)) = (citations, workspace_id.as_deref()) {
            tx.query("DELETE FROM links WHERE from_type = 'memory_card' AND from_id = ?1 AND relation_type = 'cites'")
                .bind(card_id)
                .execute()
                .await?;
            for citation in citations {
                insert_citation_link(&mut tx, workspace_id, card_id, citation, &now).await?;
            }
        }
        crate::memory_revisions::snapshot_memory_card(&mut tx, card_id, None, None, author).await?;
        tx.commit().await?;
        self.get_memory_card(card_id).await.map(|detail| detail.card)
    }

    pub async fn delete_memory_card(&self, card_id: &str) -> Result<()> {
        self.delete_memory_card_by(card_id, None).await
    }

    /// Deletes a card, keeping it in trash with its history (V0.6.15) under `deleted_by`'s name.
    pub async fn delete_memory_card_by(&self, card_id: &str, deleted_by: Option<&str>) -> Result<()> {
        let detail = self.get_memory_card(card_id).await?;
        let mut tx = self.db.begin().await?;
        crate::trash::trash_memory_card(&mut tx, card_id, deleted_by).await?;
        tx.query("DELETE FROM links WHERE workspace_id = ?1 AND from_type = 'memory_card' AND from_id = ?2")
            .bind(&detail.card.workspace_id)
            .bind(card_id)
            .execute()
            .await?;
        tx.query("DELETE FROM memory_cards WHERE id = ?1")
            .bind(card_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_memory_cards(&self, workspace_id: &str) -> Result<Vec<MemoryCardSummary>> {
        self.query_memory_cards(workspace_id, None).await
    }

    pub async fn search_memory_cards(&self, workspace_id: &str, query: &str) -> Result<Vec<MemoryCardSummary>> {
        self.query_memory_cards(workspace_id, Some(query.trim())).await
    }

    pub async fn get_memory_card(&self, card_id: &str) -> Result<MemoryCardDetail> {
        let commit = dialect::json_text(self.db.backend(), "links.metadata_json", "$.commit");
        let row = self
            .db
            .read(
                r#"
            SELECT id, workspace_id, title, body_markdown, source, confidence,
                   created_at, updated_at, metadata_json
            FROM memory_cards WHERE id = ?1
            "#,
            )
            .bind(card_id)
            .fetch_one_as::<MemoryCardRow>()
            .await?;
        let evidence_rows = self
            .db
            .read(format!(
                r#"
            SELECT
              links.id AS link_id,
              links.to_id AS target_id,
              links.to_type AS target_type,
              artifacts.id AS artifact_id,
              chunks.id AS chunk_id,
              artifacts.title AS title,
              artifacts.path AS path,
              artifacts.source_id AS source_id,
              chunks.heading_path AS heading_path,
              lifecycle.status AS review_status,
              chunks.start_line AS start_line,
              chunks.end_line AS end_line,
              {commit} AS "commit"
            FROM links
            LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
            LEFT JOIN artifacts ON artifacts.id = CASE
              WHEN links.to_type = 'artifact' THEN links.to_id
              ELSE chunks.artifact_id
            END
            LEFT JOIN artifact_lifecycle lifecycle ON lifecycle.artifact_id = artifacts.id
            WHERE links.from_type = 'memory_card' AND links.from_id = ?1
            ORDER BY links.created_at ASC, links.id ASC
            "#
            ))
            .bind(card_id)
            .fetch_all_as::<MemoryEvidenceRow>()
            .await?;
        let mut evidence = evidence_rows.into_iter().map(MemoryEvidence::from).collect::<Vec<_>>();
        if evidence.iter().any(|cited| !cited.exists) {
            // What is gone keeps the name the card's newest revision has for it.
            let kept = self.missing_cited_targets(card_id).await?;
            for cited in evidence.iter_mut().filter(|cited| !cited.exists) {
                if let Some(found) = kept.iter().find(|citation| citation.target_id == cited.target_id) {
                    cited.title = Some(found.title.clone()).filter(|title| !title.is_empty());
                    cited.path = Some(found.path.clone()).filter(|path| !path.is_empty());
                }
            }
        }
        let review = self
            .memory_review_reasons(&row.workspace_id, Some(card_id))
            .await?
            .remove(card_id)
            .unwrap_or_default();
        let revision = self
            .db
            .read("SELECT COALESCE(MAX(revision), 0) FROM memory_card_revisions WHERE card_id = ?1")
            .bind(card_id)
            .scalar::<i64>()
            .await?;
        Ok(MemoryCardDetail {
            card: MemoryCard::from(row),
            evidence,
            review,
            revision,
        })
    }

    pub(crate) async fn query_memory_cards(
        &self,
        workspace_id: &str,
        search: Option<&str>,
    ) -> Result<Vec<MemoryCardSummary>> {
        let rows = if let Some(search) = search.filter(|value| !value.is_empty()) {
            // Every word must be in the card's title, its body or the title of a file it cites. The best match is first,
            // and a word in the title counts most.
            let Some(words) = card_query(search) else {
                return Ok(Vec::new());
            };
            let found = found_cards(self.db.backend());
            self.db
                .read(format!(
                    r#"
                WITH found AS ({found})
                SELECT memory_cards.id, memory_cards.workspace_id, memory_cards.title,
                       substr(memory_cards.body_markdown, 1, 220) AS body_excerpt,
                       memory_cards.source,
                       (SELECT COUNT(*) FROM links
                        WHERE links.from_type = 'memory_card' AND links.from_id = memory_cards.id) AS evidence_count,
                       memory_cards.created_at, memory_cards.updated_at
                FROM found
                JOIN memory_cards ON memory_cards.id = found.card_id
                ORDER BY found.score DESC, memory_cards.updated_at DESC, memory_cards.id
                "#
                ))
                .bind(workspace_id)
                .bind(self.db.words(&words))
                .fetch_all_as::<MemoryCardSummaryRow>()
                .await?
        } else {
            self.db
                .read(
                    r#"
                SELECT memory_cards.id, memory_cards.workspace_id, memory_cards.title,
                       substr(memory_cards.body_markdown, 1, 220) AS body_excerpt,
                       memory_cards.source, COUNT(links.id) AS evidence_count,
                       memory_cards.created_at, memory_cards.updated_at
                FROM memory_cards
                LEFT JOIN links ON links.from_type = 'memory_card' AND links.from_id = memory_cards.id
                WHERE memory_cards.workspace_id = ?1
                GROUP BY memory_cards.id
                ORDER BY memory_cards.updated_at DESC, memory_cards.title ASC, memory_cards.id ASC
                "#,
                )
                .bind(workspace_id)
                .fetch_all_as::<MemoryCardSummaryRow>()
                .await?
        };
        let mut review = self.memory_review_reasons(workspace_id, None).await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let mut summary = MemoryCardSummary::from(row);
                summary.needs_review = review.remove(&summary.id).is_some_and(|reasons| !reasons.is_empty());
                summary
            })
            .collect())
    }

    /// The summaries of these cards of a workspace, in the order the ids are given.
    pub async fn memory_cards_by_ids(&self, workspace_id: &str, ids: &[String]) -> Result<Vec<MemoryCardSummary>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = db::Statement::new(
            "SELECT memory_cards.id, memory_cards.workspace_id, memory_cards.title, \
                    substr(memory_cards.body_markdown, 1, 220) AS body_excerpt, memory_cards.source, \
                    (SELECT COUNT(*) FROM links \
                     WHERE links.from_type = 'memory_card' AND links.from_id = memory_cards.id) AS evidence_count, \
                    memory_cards.created_at, memory_cards.updated_at \
             FROM memory_cards WHERE memory_cards.workspace_id = ",
        );
        query.push_bind(workspace_id);
        query.push(" AND memory_cards.id IN ");
        query.push_list(ids);
        let rows = self
            .db
            .read_statement(query)
            .fetch_all_as::<MemoryCardSummaryRow>()
            .await?;
        let mut review = self.memory_review_reasons(workspace_id, None).await?;
        let mut cards = rows
            .into_iter()
            .map(|row| {
                let mut summary = MemoryCardSummary::from(row);
                summary.needs_review = review.remove(&summary.id).is_some_and(|reasons| !reasons.is_empty());
                summary
            })
            .collect::<Vec<_>>();
        cards.sort_by_key(|card| ids.iter().position(|id| *id == card.id));
        Ok(cards)
    }

    /// Memory cards whose evidence changed, with why, the longest-waiting
    /// first (by when the card was last written).
    pub async fn memory_cards_needing_review(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<(MemoryCardSummary, Vec<MemoryReviewReason>)>> {
        let mut reasons = self.memory_review_reasons(workspace_id, None).await?;
        reasons.retain(|_, list| !list.is_empty());
        if reasons.is_empty() {
            return Ok(Vec::new());
        }
        let mut cards = self.query_memory_cards(workspace_id, None).await?;
        cards.retain(|card| reasons.contains_key(&card.id));
        cards.sort_by(|left, right| left.updated_at.cmp(&right.updated_at));
        Ok(cards
            .into_iter()
            .map(|card| {
                let list = reasons.remove(&card.id).unwrap_or_default();
                (card, list)
            })
            .collect())
    }

    /// Why memory cards need another look, by card id: a cited passage or file
    /// that no longer exists, a cited file marked outdated or superseded, or a
    /// cited file updated after the card was last written. Cards whose
    /// evidence is as it was are absent. Passages are identified by content,
    /// so a cited passage that is still there has not changed.
    pub async fn memory_review_reasons(
        &self,
        workspace_id: &str,
        only_card: Option<&str>,
    ) -> Result<HashMap<String, Vec<MemoryReviewReason>>> {
        let mut query = db::Statement::new(
            r#"
            SELECT links.from_id AS card_id, links.to_type, links.to_id,
                   memory_cards.updated_at AS card_updated_at,
                   chunks.id AS chunk_id,
                   target.id AS artifact_id, target.title AS title, target.updated_at AS artifact_updated_at,
                   artifact_lifecycle.status AS status,
                   successor.title AS successor_title
            FROM links
            JOIN memory_cards ON memory_cards.id = links.from_id
            LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
            LEFT JOIN artifacts AS target ON target.id = CASE
              WHEN links.to_type = 'artifact' THEN links.to_id
              ELSE chunks.artifact_id
            END
            LEFT JOIN artifact_lifecycle ON artifact_lifecycle.artifact_id = target.id
            LEFT JOIN artifacts AS successor ON successor.id = artifact_lifecycle.superseded_by_artifact_id
            WHERE links.workspace_id = "#,
        );
        query.push_bind(workspace_id);
        query.push(" AND links.from_type = 'memory_card'");
        if let Some(card_id) = only_card {
            query.push(" AND links.from_id = ");
            query.push_bind(card_id);
        }
        query.push(" ORDER BY links.created_at, links.id");
        let rows = self.db.read_statement(query).fetch_all().await?;
        let mut reasons: HashMap<String, Vec<MemoryReviewReason>> = HashMap::new();
        for row in rows {
            let card_id: String = row.get(0)?;
            let to_type: String = row.get(1)?;
            let artifact_id: Option<String> = row.get(5)?;
            let title: Option<String> = row.get(6)?;
            let reason = if artifact_id.is_none() {
                Some(MemoryReviewReason {
                    kind: "missing".to_owned(),
                    artifact_id: None,
                    title: None,
                    detail: if to_type == "chunk" {
                        "A passage this card cites was changed or removed.".to_owned()
                    } else {
                        "A file this card cites no longer exists.".to_owned()
                    },
                })
            } else if matches!(
                row.get::<Option<String>>(8)?.as_deref(),
                Some("outdated" | "superseded")
            ) {
                let name = title.clone().unwrap_or_default();
                let successor: Option<String> = row.get(9)?;
                Some(MemoryReviewReason {
                    kind: "retired".to_owned(),
                    artifact_id: artifact_id.clone(),
                    title: title.clone(),
                    detail: match successor {
                        Some(next) => format!("{name} is marked outdated; {next} replaces it."),
                        None => format!("{name} is marked outdated."),
                    },
                })
            } else if to_type == "artifact"
                && row.get::<Option<String>>(7)?.as_deref() > Some(row.get::<String>(3)?.as_str())
            {
                let name = title.clone().unwrap_or_default();
                Some(MemoryReviewReason {
                    kind: "changed".to_owned(),
                    artifact_id: artifact_id.clone(),
                    title: title.clone(),
                    detail: format!("{name} was updated after this card was written."),
                })
            } else {
                None
            };
            if let Some(reason) = reason {
                reasons.entry(card_id).or_default().push(reason);
            }
        }
        Ok(reasons)
    }

    pub(crate) async fn validate_memory_evidence(&self, workspace_id: &str, citation: &Citation) -> Result<()> {
        let exists = if let Some(chunk_id) = &citation.chunk_id {
            self.db
                .read("SELECT COUNT(*) FROM chunks WHERE id = ?1 AND workspace_id = ?2")
                .bind(chunk_id)
                .bind(workspace_id)
                .scalar::<i64>()
                .await?
        } else {
            self.db
                .read("SELECT COUNT(*) FROM artifacts WHERE id = ?1 AND workspace_id = ?2")
                .bind(&citation.artifact_id)
                .bind(workspace_id)
                .scalar::<i64>()
                .await?
        };
        if exists == 0 {
            repomemo_domain::bail_invalid!("A cited evidence record is missing from this workspace.");
        }
        Ok(())
    }
}

/// Links a memory card to what it cites: the passage when there is one, else
/// the whole file.
/// The metadata of a citation's link: the commit it names, when it names one that looks like a commit id (V0.3.14).
fn cited_commit_metadata(citation: &Citation) -> String {
    match citation.commit.as_deref().map(str::trim) {
        Some(commit)
            if (7..=64).contains(&commit.len()) && commit.chars().all(|character| character.is_ascii_hexdigit()) =>
        {
            serde_json::json!({ "commit": commit.to_ascii_lowercase() }).to_string()
        }
        _ => "{}".to_owned(),
    }
}

async fn insert_citation_link(
    tx: &mut db::Tx,
    workspace_id: &str,
    card_id: &str,
    citation: &Citation,
    now: &str,
) -> Result<()> {
    let (target_id, target_type) = citation
        .chunk_id
        .as_ref()
        .map(|chunk_id| (chunk_id.as_str(), "chunk"))
        .unwrap_or((citation.artifact_id.as_str(), "artifact"));
    tx.query(
        r#"
        INSERT INTO links (
          id, workspace_id, from_id, from_type, to_id, to_type,
          relation_type, confidence, created_by, metadata_json, created_at
        ) VALUES (?1, ?2, ?3, 'memory_card', ?4, ?5, 'cites', ?6, 'user', ?7, ?8)
        "#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace_id)
    .bind(card_id)
    .bind(target_id)
    .bind(target_type)
    .bind(citation.confidence)
    .bind(cited_commit_metadata(citation))
    .bind(now)
    .execute()
    .await?;
    Ok(())
}

#[cfg(test)]
mod card_tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_card_is_written_cited_changed_and_deleted(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let cite = Citation {
                artifact_id: file.clone(),
                chunk_id: None,
                title: "guide.md".to_owned(),
                path: "guide.md".to_owned(),
                start_line: None,
                end_line: None,
                confidence: Some(0.5),
                commit: Some("ABCDEF1".to_owned()),
                last_author: None,
                last_changed_at: None,
                locator: None,
            };
            let card = storage
                .create_memory_card_by(&workspace, "Retries", "Wait, then retry.", "user", None, &[cite], Some(&user))
                .await
                .unwrap();
            let detail = storage.get_memory_card(&card.id).await.unwrap();
            assert_eq!((detail.revision, detail.evidence[0].commit.as_deref()), (1, Some("abcdef1")));
            assert!(storage
                .update_memory_card_expecting(&card.id, "Retries", "No.", "user", None, None, Some(9))
                .await
                .is_err());
            storage.update_memory_card(&card.id, "Retries", "Wait longer.", "user", None, None).await.unwrap();
            let listed = storage.list_memory_cards(&workspace).await.unwrap();
            assert_eq!((listed[0].evidence_count, listed[0].body_excerpt.as_str()), (1, "Wait longer."));
            let ids = [card.id.clone()];
            assert_eq!(storage.memory_cards_by_ids(&workspace, &ids).await.unwrap().len(), 1);
            assert!(storage.memory_cards_needing_review(&workspace).await.unwrap().is_empty());
            storage.delete_memory_card_by(&card.id, Some(&user)).await.unwrap();
            assert!(storage.list_memory_cards(&workspace).await.unwrap().is_empty());
        }
    }

    crate::tests_postgres::on_both! {
        async fn of_two_saves_made_at_once_one_is_a_conflict(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let card = storage.create_memory_card(&workspace, "Backoff", "Wait.", "user", None, &[]).await.unwrap().id;
            let save = |text: &'static str| storage.update_memory_card_by(&card, "Backoff", text, "user", None, None, Some(1), Some(&user));
            let (left, right) = tokio::join!(save("Wait one second."), save("Wait two seconds."));
            assert_eq!(usize::from(left.is_ok()) + usize::from(right.is_ok()), 1);
            assert!(left.err().or(right.err()).unwrap().to_string().contains("was saved again"));

            let new = |title: &str, version| crate::NewCollaborationTask {
                title: title.into(), status: "open".into(), priority: "low".into(), expected_version: version, ..Default::default()
            };
            let task = storage.create_collaboration_task(&workspace, &user, new("Task", None)).await.unwrap();
            let (left, right) = tokio::join!(
                storage.update_collaboration_task(&task.id, new("Left", Some(task.version))),
                storage.update_collaboration_task(&task.id, new("Right", Some(task.version))),
            );
            let saved = |update| matches!(update, crate::TaskUpdate::Saved(_));
            assert_eq!(usize::from(saved(left.unwrap())) + usize::from(saved(right.unwrap())), 1);
        }
    }
}
