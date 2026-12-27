//! Semantic search vectors. A workspace with an enabled `embedding` provider
//! gets every chunk embedded in the background; search and Ask then combine
//! keyword and nearest-neighbour results. Without one, search stays keyword
//! only and nothing leaves the server.

use anyhow::{bail, Result};
use repomemo_ai::{provider_from_settings, AiProvider};
use repomemo_domain::ProviderSettings;
use repomemo_storage::EmbeddingCandidate;
use serde_json::json;

use crate::RepoMemoCore;

/// The setting of a workspace that names the service and the model its searches by meaning use.
const VECTORS_OF: &str = "vectors_of";
/// Chunks sent to the provider per request.
const EMBED_BATCH: i64 = 32;
/// Passages, and characters in all, for one request to a cloud provider (V0.14.106): they take 2,048 texts and 300,000 tokens.
const CLOUD_BATCH: i64 = 256;
const CLOUD_BATCH_CHARS: usize = 400_000;
/// The providers and models that refused a large batch since the server started.
static SMALL_BATCHES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn provider_and_model(settings: &ProviderSettings) -> String {
    let address = settings.base_url.as_deref().unwrap_or_default();
    format!(
        "{} {address} {}",
        settings.provider_type,
        settings.embedding_model_name()
    )
}

/// The model that runs in the server, for a workspace that has no other (V0.14.107).
fn built_in_settings(workspace_id: &str) -> ProviderSettings {
    ProviderSettings {
        id: repomemo_ai::BUILT_IN.to_owned(),
        workspace_id: Some(workspace_id.to_owned()),
        provider_type: repomemo_ai::BUILT_IN.to_owned(),
        name: "Built-in model".to_owned(),
        base_url: None,
        model: None,
        embedding_model: Some(repomemo_ai::BUILT_IN_MODEL.to_owned()),
        enabled: true,
        metadata: json!({ "purpose": "embedding" }),
        api_key: None,
    }
}

/// How many passages one request to this provider holds: a program on the same network is often started with a limit of 32.
fn batch_size(settings: &ProviderSettings) -> i64 {
    let refused = SMALL_BATCHES
        .lock()
        .is_ok_and(|small| small.contains(&provider_and_model(settings)));
    if refused || !repomemo_ai::is_cloud_endpoint(&settings.provider_type, settings.base_url.as_deref()) {
        EMBED_BATCH
    } else {
        CLOUD_BATCH
    }
}
/// The most batches of memory cards embedded in one pass.
const CARD_BATCHES: usize = 10;
/// Longest text embedded per chunk. Embedding models truncate long input on
/// their own, often far earlier; this keeps requests a sane size.
const EMBED_TEXT_CHARS: usize = 6_000;

/// Rough tokens of a text of this many characters: providers report none for search vectors or image descriptions.
pub(crate) fn estimated_tokens(characters: usize) -> i64 {
    characters.div_ceil(4) as i64
}

/// Result of a background embedding pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddingRun {
    /// No enabled embedding provider; nothing to do.
    NotConfigured,
    /// Every chunk already had a vector from the current model.
    UpToDate,
    Embedded(usize),
    /// This workspace used its fair turn; more chunks remain for the next pass.
    Yielded(usize),
    Cancelled(usize),
    /// The workspace used up its daily allowance of background AI calls; the
    /// rest is embedded after midnight UTC.
    BudgetSpent(usize),
}

/// What rebuilding a workspace's vectors would involve.
#[derive(Debug, Clone)]
pub struct EmbeddingRebuildPlan {
    /// The model that would embed the passages; `None` without an enabled embedding provider.
    pub model: Option<String>,
    pub passages: i64,
    /// Vectors stored now, from any model.
    pub stored_vectors: i64,
    /// Provider requests the pass makes (one per batch of passages).
    pub provider_calls: i64,
    /// The workspace's daily allowance of background AI calls (0 is unlimited).
    pub daily_limit: u32,
}

impl RepoMemoCore {
    /// The files whose text may not go to this model (V0.13.71): those of folders closed to CAIRN, when the model is outside the network.
    pub(crate) async fn kept_here(
        &self,
        workspace_id: &str,
        settings: &ProviderSettings,
    ) -> Result<std::collections::HashSet<String>> {
        if repomemo_ai::leaves_the_network(settings) {
            self.storage.closed_artifact_ids(workspace_id).await
        } else {
            Ok(Default::default())
        }
    }

    /// The enabled provider set up for embeddings, if any.
    pub async fn embedding_provider_for_workspace(&self, workspace_id: &str) -> Result<Option<ProviderSettings>> {
        Ok(self
            .storage
            .list_provider_settings(workspace_id)
            .await?
            .into_iter()
            .find(|settings| settings.enabled && settings.purpose() == "embedding")
            .or_else(|| repomemo_ai::built_in().map(|_| built_in_settings(workspace_id)))
            .filter(|settings| repomemo_ai::may_be_called(settings).is_ok()))
    }

    /// `(embedded, total)` chunk counts for the current embedding model, or
    /// `None` when the workspace has no embedding provider.
    pub async fn embedding_coverage(&self, workspace_id: &str) -> Result<Option<(i64, i64)>> {
        match self.embedding_provider_for_workspace(workspace_id).await? {
            Some(settings) => Ok(Some(
                self.storage
                    .embedding_coverage(workspace_id, settings.embedding_model_name())
                    .await?,
            )),
            None => Ok(None),
        }
    }

    /// What rebuilding a workspace's vectors would cost, for a dry run.
    pub async fn embedding_rebuild_plan(&self, workspace_id: &str) -> Result<EmbeddingRebuildPlan> {
        let model = self.embedding_provider_for_workspace(workspace_id).await?;
        let batch = model.as_ref().map_or(EMBED_BATCH, batch_size);
        let model = model.map(|settings| settings.embedding_model_name().to_owned());
        let (_, passages) = self
            .storage
            .embedding_coverage(workspace_id, model.as_deref().unwrap_or(""))
            .await?;
        let stored_vectors = self.storage.embedding_count(workspace_id).await?;
        Ok(EmbeddingRebuildPlan {
            model,
            passages,
            stored_vectors,
            provider_calls: (passages + batch - 1) / batch,
            daily_limit: self.ai_budget.daily_limit(),
        })
    }

    /// Removes the workspace's stored vectors so the next embedding pass makes
    /// every one again. The caller asks the embedding queue to run it.
    pub async fn clear_embeddings(&self, workspace_id: &str) -> Result<u64> {
        self.storage.clear_workspace_embeddings(workspace_id).await
    }

    /// Files that the current indexer has not indexed yet (never, or by an
    /// older version): what a whole-workspace re-index would do.
    pub async fn stale_artifact_count(&self, workspace_id: &str) -> Result<usize> {
        Ok(self
            .storage
            .list_artifacts_needing_index(Some(workspace_id), repomemo_indexer::INDEXER_VERSION, true)
            .await?
            .len())
    }

    /// Embeds every chunk that has no vector from the current embedding
    /// model, as a tracked `embedding` job. Chunks whose text did not change
    /// keep their vector across re-indexing, so after the first pass only new
    /// or edited passages are sent.
    pub async fn embed_missing_chunks(&self, workspace_id: &str) -> Result<EmbeddingRun> {
        self.embed_missing_chunks_limited(workspace_id, None).await
    }

    /// Limit one pass so another workspace can use the embedding worker next.
    pub async fn embed_missing_chunks_limited(
        &self,
        workspace_id: &str,
        max_batches: Option<usize>,
    ) -> Result<EmbeddingRun> {
        let Some(settings) = self.embedding_provider_for_workspace(workspace_id).await? else {
            return Ok(EmbeddingRun::NotConfigured);
        };
        if self.embedding_is_stopped(workspace_id).await? {
            return Ok(EmbeddingRun::Cancelled(0));
        }
        let model = settings.embedding_model_name().to_owned();
        let (embedded, total) = self.storage.embedding_coverage(workspace_id, &model).await?;
        let missing = total - embedded;
        if missing <= 0 {
            self.search_by(workspace_id, &settings).await?;
            return Ok(EmbeddingRun::UpToDate);
        }
        let left_out = self.kept_here(workspace_id, &settings).await?;
        let waiting = self
            .storage
            .chunks_missing_embeddings(workspace_id, &model, 1, &left_out);
        if waiting.await?.is_empty() {
            self.search_by(workspace_id, &settings).await?;
            return Ok(EmbeddingRun::UpToDate);
        }
        let provider = provider_from_settings(settings.clone())?;
        let job = self
            .storage
            .create_job(workspace_id, None, "embedding", "embedding_chunks", Some(missing))
            .await?;
        let mut completed = 0_usize;
        let mut batches = 0_usize;
        loop {
            if self.storage.is_job_cancel_requested(&job.id).await? || self.embedding_is_stopped(workspace_id).await? {
                self.storage
                    .update_indexing_job(&job.id, "cancelled", "cancelled", completed as i64, None)
                    .await?;
                return Ok(EmbeddingRun::Cancelled(completed));
            }
            let mut batch = self
                .storage
                .chunks_missing_embeddings(workspace_id, &model, batch_size(&settings), &left_out)
                .await?;
            if batch.is_empty() {
                break;
            }
            let mut characters = 0;
            let fits = batch.iter().take_while(|candidate| {
                characters += candidate.text.chars().count().min(EMBED_TEXT_CHARS);
                characters <= CLOUD_BATCH_CHARS
            });
            let fits = fits.count().max(1);
            batch.truncate(fits);
            if !self.organization_budget_allows(workspace_id, &settings).await? {
                self.storage
                    .update_indexing_job(
                        &job.id,
                        "failed",
                        "organization_budget_used",
                        completed as i64,
                        Some("Your organization used its monthly CAIRN budget. Embedding continues next month, and keyword search keeps working."),
                    )
                    .await?;
                return Ok(EmbeddingRun::BudgetSpent(completed));
            }
            let spend = self.spend_ai_call(workspace_id, "embedding").await?;
            if !spend.allowed && settings.provider_type != repomemo_ai::BUILT_IN {
                let reason = format!(
                    "The workspace reached its daily limit of {} background AI calls. Embedding continues tomorrow, and keyword search keeps working.",
                    spend.limit
                );
                self.storage
                    .update_indexing_job(
                        &job.id,
                        "failed",
                        "daily_budget_reached",
                        completed as i64,
                        Some(&reason),
                    )
                    .await?;
                return Ok(EmbeddingRun::BudgetSpent(completed));
            }
            let texts = batch.iter().map(embedding_text).collect::<Vec<_>>();
            let tokens = estimated_tokens(texts.iter().map(|text| text.chars().count()).sum());
            let vectors = match provider.embed(texts, json!({})).await {
                Ok(vectors) => vectors,
                // The provider may take fewer at once: the same passages go again in small batches.
                Err(error) if batch.len() as i64 > EMBED_BATCH => {
                    tracing::warn!(error = %format!("{error:#}"), "A large embedding request failed; smaller ones follow");
                    if let Ok(mut small) = SMALL_BATCHES.lock() {
                        small.push(provider_and_model(&settings));
                    }
                    continue;
                }
                Err(error) => {
                    let reason = format!("{error:#}");
                    self.storage
                        .update_indexing_job(&job.id, "failed", "embedding_failed", completed as i64, Some(&reason))
                        .await?;
                    bail!("{reason}");
                }
            };
            self.storage.record_ai_tokens(workspace_id, "embedding", tokens).await?;
            let count = batch.len();
            self.storage
                .upsert_embeddings(
                    workspace_id,
                    &model,
                    batch
                        .into_iter()
                        .map(|candidate| candidate.chunk_id)
                        .zip(vectors)
                        .collect(),
                )
                .await?;
            completed += count;
            batches += 1;
            self.storage
                .update_indexing_job(&job.id, "running", "embedding_chunks", completed as i64, None)
                .await?;
            if max_batches.is_some_and(|limit| batches >= limit.max(1)) && completed < missing as usize {
                self.storage
                    .update_indexing_job(
                        &job.id,
                        "completed",
                        "yielded_to_other_workspace",
                        completed as i64,
                        None,
                    )
                    .await?;
                return Ok(EmbeddingRun::Yielded(completed));
            }
        }
        self.search_by(workspace_id, &settings).await?;
        self.storage
            .update_indexing_job(&job.id, "completed", "embedded_chunks", completed as i64, None)
            .await?;
        Ok(EmbeddingRun::Embedded(completed))
    }

    /// Embeds the memory cards that have no current vector, under the same budgets as passages (V0.11.291). Returns how
    /// many were embedded.
    pub async fn embed_missing_cards(&self, workspace_id: &str) -> Result<usize> {
        let Some(settings) = self.embedding_provider_for_workspace(workspace_id).await? else {
            return Ok(0);
        };
        let model = settings.embedding_model_name().to_owned();
        // Cards change over with the passages.
        if self.searching_model(workspace_id, &settings).await? != model {
            return Ok(0);
        }
        let mut embedded = 0;
        for _ in 0..CARD_BATCHES {
            let batch = self
                .storage
                .memory_cards_missing_embeddings(workspace_id, &model, EMBED_BATCH)
                .await?;
            if batch.is_empty()
                || !self.organization_budget_allows(workspace_id, &settings).await?
                || (!self.spend_ai_call(workspace_id, "embedding").await?.allowed
                    && settings.provider_type != repomemo_ai::BUILT_IN)
            {
                break;
            }
            let texts = batch
                .iter()
                .map(|(_, _, text)| text.chars().take(EMBED_TEXT_CHARS).collect::<String>())
                .collect::<Vec<_>>();
            let tokens = estimated_tokens(texts.iter().map(|text| text.chars().count()).sum());
            let vectors = provider_from_settings(settings.clone())?
                .embed(texts, json!({}))
                .await?;
            self.storage.record_ai_tokens(workspace_id, "embedding", tokens).await?;
            for ((card_id, updated_at, _), vector) in batch.iter().zip(&vectors) {
                self.storage
                    .upsert_memory_card_embedding(workspace_id, &model, card_id, updated_at, vector)
                    .await?;
                embedded += 1;
            }
        }
        Ok(embedded)
    }

    /// From here on, searches by meaning use the vectors of this model.
    async fn search_by(&self, workspace_id: &str, settings: &ProviderSettings) -> Result<()> {
        let model = settings.embedding_model_name();
        let used = json!([settings.provider_type, settings.base_url, model]);
        if self.storage.workspace_settings(workspace_id).await?[VECTORS_OF] != used {
            self.storage
                .set_workspace_setting(workspace_id, VECTORS_OF, used)
                .await?;
        }
        self.storage.drop_other_vectors(workspace_id, model).await
    }

    /// The model searches by meaning use: the one before a change until every passage has its new vector (V0.14.83), when the
    /// same service answers for both.
    pub(crate) async fn searching_model(&self, workspace_id: &str, settings: &ProviderSettings) -> Result<String> {
        let chosen = settings.embedding_model_name();
        let kept = self.storage.workspace_settings(workspace_id).await?;
        let service = json!([settings.provider_type, settings.base_url]);
        let before = &kept[VECTORS_OF];
        if let Some(before) = before[2]
            .as_str()
            .filter(|_| before[0] == service[0] && before[1] == service[1])
        {
            if before != chosen && self.storage.embedding_coverage(workspace_id, before).await?.0 > 0 {
                return Ok(before.to_owned());
            }
        }
        Ok(chosen.to_owned())
    }

    /// The vector of a search query and the model that produced it. Uses the
    /// workspace's embedding provider, or else `fallback_provider_id` when it
    /// is a provider saved without a purpose (the single-provider desktop
    /// setup, which embeds with its text provider). `Ok(None)` means semantic
    /// search is not set up; `Err` is a provider failure.
    pub(crate) async fn query_embedding(
        &self,
        workspace_id: &str,
        fallback_provider_id: Option<&str>,
        query: &str,
    ) -> Result<Option<(String, Vec<f32>)>> {
        let mut settings = match self.embedding_provider_for_workspace(workspace_id).await? {
            Some(settings) => settings,
            None => match fallback_provider_id {
                Some(provider_id) => {
                    let settings = self.storage.get_provider_settings(provider_id).await?;
                    if settings.has_explicit_purpose() || !settings.enabled {
                        return Ok(None);
                    }
                    settings
                }
                None => return Ok(None),
            },
        };
        // A spent organization budget leaves the search to keywords (V0.11.82).
        if !self.organization_budget_allows(workspace_id, &settings).await? {
            return Ok(None);
        }
        let query = repomemo_retrieval::said(query);
        if query.is_empty() {
            return Ok(None);
        }
        let model = self.searching_model(workspace_id, &settings).await?;
        settings.embedding_model = Some(model.clone());
        let provider = provider_from_settings(settings)?;
        self.storage
            .record_ai_tokens(workspace_id, "embedding", estimated_tokens(query.chars().count()))
            .await?;
        let vector = provider
            .embed(vec![query], json!({ "query": true }))
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        Ok((!vector.is_empty()).then_some((model, vector)))
    }
}

/// The workspace setting that stops embedding (V0.14.108).
const EMBEDDING_STOPPED: &str = "embedding_stopped";

impl RepoMemoCore {
    pub async fn embedding_progress(&self, workspace_id: &str) -> Result<repomemo_domain::EmbeddingProgress> {
        let stopped = self.embedding_is_stopped(workspace_id).await?;
        let Some(settings) = self.embedding_provider_for_workspace(workspace_id).await? else {
            return Ok(repomemo_domain::EmbeddingProgress {
                stopped,
                ..Default::default()
            });
        };
        let model = settings.embedding_model_name();
        let (embedded, total) = self.storage.embedding_coverage(workspace_id, model).await?;
        Ok(repomemo_domain::EmbeddingProgress {
            configured: true,
            embedded,
            total,
            per_minute: self.storage.vectors_written_in(workspace_id, model, 10).await? / 10,
            stopped,
        })
    }

    /// Stops embedding after the request under way, or lets it go on; the caller asks the queue for a pass then.
    pub async fn stop_embedding(&self, workspace_id: &str, stopped: bool) -> Result<()> {
        let stopped = json!(stopped);
        self.storage
            .set_workspace_setting(workspace_id, EMBEDDING_STOPPED, stopped)
            .await?;
        Ok(())
    }

    async fn embedding_is_stopped(&self, workspace_id: &str) -> Result<bool> {
        let settings = self.storage.workspace_settings(workspace_id).await?;
        Ok(settings
            .get(EMBEDDING_STOPPED)
            .and_then(|stopped| stopped.as_bool())
            .unwrap_or(false))
    }
}

/// The text embedded for a chunk: its folder, file title, kind and heading first, so a
/// passage is found by what it is about and not only by the words in it.
fn embedding_text(candidate: &EmbeddingCandidate) -> String {
    let folder = candidate.path.replace('\\', "/");
    let mut text = folder
        .rsplit_once('/')
        .map_or(String::new(), |(folder, _)| format!("{folder} > "));
    text.push_str(&candidate.title);
    // A kind that tells a file apart (V0.14.73).
    if matches!(
        candidate.artifact_type.as_str(),
        "decision" | "runbook" | "incident" | "note" | "issue"
    ) {
        text.push_str(&format!(" ({})", candidate.artifact_type));
    }
    if let Some(heading) = candidate.heading_path.as_deref().filter(|heading| !heading.is_empty()) {
        text.push_str(" > ");
        text.push_str(heading);
    }
    text.push_str("\n\n");
    text.push_str(&candidate.text);
    text.chars().take(EMBED_TEXT_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn embedding_stops_and_goes_on() {
        let directory = std::env::temp_dir().join(format!("repomemo-stop-embedding-{}", std::process::id()));
        let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
        let workspace = core.create_workspace("Stops".to_owned()).await.unwrap().id;
        let note = core
            .import_text(
                workspace.clone(),
                "Note".to_owned(),
                "The harbour closes at noon.".to_owned(),
                None,
            )
            .await
            .unwrap();
        core.index_artifact(note.id).await.unwrap();
        // Nothing listens there: a request would be an error.
        let settings = ProviderSettings {
            base_url: Some("http://127.0.0.1:9".to_owned()),
            ..embedding_settings(&workspace)
        };
        core.storage().save_provider_settings(settings).await.unwrap();
        core.stop_embedding(&workspace, true).await.unwrap();
        assert_eq!(
            core.embed_missing_chunks(&workspace).await.unwrap(),
            EmbeddingRun::Cancelled(0)
        );
        let progress = core.embedding_progress(&workspace).await.unwrap();
        assert!(progress.stopped && progress.configured && progress.embedded == 0 && progress.total == 1);
        core.stop_embedding(&workspace, false).await.unwrap();
        assert!(!core.embedding_progress(&workspace).await.unwrap().stopped);
        assert!(
            core.embed_missing_chunks(&workspace).await.is_err(),
            "it asks the model again"
        );
        core.storage().close().await;
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_provider_that_refused_a_large_request_gets_small_ones() {
        let with = |kind: &str, model: &str| ProviderSettings {
            provider_type: kind.to_owned(),
            embedding_model: Some(model.to_owned()),
            ..embedding_settings("w")
        };
        assert_eq!(batch_size(&with("ollama", "small")), EMBED_BATCH);
        assert_eq!(batch_size(&with("openrouter", "refuses")), CLOUD_BATCH);
        SMALL_BATCHES
            .lock()
            .unwrap()
            .push(provider_and_model(&with("openrouter", "refuses")));
        assert_eq!(batch_size(&with("openrouter", "refuses")), EMBED_BATCH);
        assert_eq!(batch_size(&with("openrouter", "takes them")), CLOUD_BATCH);
    }

    fn embedding_settings(workspace_id: &str) -> ProviderSettings {
        ProviderSettings {
            id: String::new(),
            workspace_id: Some(workspace_id.to_owned()),
            provider_type: "ollama".to_owned(),
            name: "Embeddings".to_owned(),
            base_url: None,
            model: None,
            embedding_model: Some("one".to_owned()),
            enabled: true,
            metadata: json!({ "purpose": "embedding" }),
            api_key: None,
        }
    }

    #[tokio::test]
    async fn the_model_before_answers_until_the_new_one_has_every_passage() {
        let directory = std::env::temp_dir().join(format!("repomemo-two-models-{}", std::process::id()));
        let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
        let workspace = core.create_workspace("Models".to_owned()).await.unwrap().id;
        let text = "The harbour closes at noon.".to_owned();
        let note = core
            .import_text(workspace.clone(), "Note".to_owned(), text, None)
            .await
            .unwrap();
        core.index_artifact(note.id.clone()).await.unwrap();
        let passage = core
            .storage()
            .list_chunks_for_artifact(&note.id)
            .await
            .unwrap()
            .remove(0)
            .id;
        let with = |model: &str| ProviderSettings {
            id: String::new(),
            workspace_id: Some(workspace.clone()),
            provider_type: "ollama".to_owned(),
            name: "Embeddings".to_owned(),
            base_url: None,
            model: None,
            embedding_model: Some(model.to_owned()),
            enabled: true,
            metadata: json!({ "purpose": "embedding" }),
            api_key: None,
        };
        let vector = |size: usize| vec![(passage.clone(), vec![1.0; size])];
        core.storage()
            .upsert_embeddings(&workspace, "old", vector(2))
            .await
            .unwrap();
        core.search_by(&workspace, &with("old")).await.unwrap();
        assert_eq!(core.searching_model(&workspace, &with("new")).await.unwrap(), "old");
        core.storage()
            .upsert_embeddings(&workspace, "new", vector(3))
            .await
            .unwrap();
        assert_eq!(core.searching_model(&workspace, &with("new")).await.unwrap(), "old");
        core.search_by(&workspace, &with("new")).await.unwrap();
        assert_eq!(core.searching_model(&workspace, &with("new")).await.unwrap(), "new");
        assert_eq!(core.storage().embedding_count(&workspace).await.unwrap(), 1);
        core.storage().close().await;
        let _ = std::fs::remove_dir_all(directory);
    }
}
