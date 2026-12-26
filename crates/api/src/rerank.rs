//! A small model that reads the question beside each passage and puts the best first (V0.14.97).

use std::time::Duration;

use anyhow::{bail, Context, Result};
use repomemo_domain::SearchResult;

/// How many results the model reads, and how much of each.
pub(crate) const READ: usize = 50;
const PASSAGE_CHARS: usize = 2_000;

/// A server of the operator that answers `/v1/rerank`, as llama.cpp, vLLM and Infinity do. The passages go to it, whatever their
/// folder allows CAIRN, so it must be on this machine or its network.
#[derive(Debug)]
pub struct Reranker {
    client: reqwest::Client,
    url: String,
    model: String,
}

#[derive(serde::Deserialize)]
struct Answer {
    results: Vec<Placed>,
}

#[derive(serde::Deserialize)]
struct Placed {
    index: usize,
    relevance_score: f64,
}

impl Reranker {
    /// `url` is the whole address, `budget` the time a search may wait for it.
    pub fn new(url: &str, model: &str, budget: Duration) -> Result<Self> {
        let parsed = reqwest::Url::parse(url).context("not an address")?;
        let host = parsed.host_str().unwrap_or_default();
        if !matches!(parsed.scheme(), "http" | "https") || !crate::remote_policy::is_local_or_private(host) {
            bail!("the address must be on this machine or its private network");
        }
        let client = reqwest::Client::builder()
            .timeout(budget)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self {
            client,
            url: url.to_owned(),
            model: model.to_owned(),
        })
    }

    async fn scores(&self, query: &str, passages: &[String]) -> Result<Vec<f64>> {
        let asked = serde_json::json!({
            "model": self.model, "query": query, "documents": passages, "top_n": passages.len(),
        });
        let answer: Answer = self
            .client
            .post(&self.url)
            .json(&asked)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let mut scores = vec![f64::NEG_INFINITY; passages.len()];
        for placed in answer.results {
            if placed.relevance_score.is_finite() {
                *scores.get_mut(placed.index).context("an unknown passage")? = placed.relevance_score;
            }
        }
        Ok(scores)
    }
}

impl crate::RepoMemoCore {
    /// Puts the first results in the order the model gives them. One that fails or is late changes nothing.
    pub(crate) async fn rerank(&self, query: &str, results: &mut [SearchResult]) {
        let Some(reranker) = &self.reranker else { return };
        let read = results.len().min(READ);
        let results = &mut results[..read];
        if read < 2 {
            return;
        }
        let ids: Vec<String> = results.iter().map(|result| result.chunk_id.clone()).collect();
        let Ok(mut texts) = self.storage.chunk_texts(&ids).await else {
            return;
        };
        let passages: Vec<String> = results
            .iter()
            .map(|result| {
                let text = texts.remove(&result.chunk_id).unwrap_or_default();
                let text: String = text.chars().take(PASSAGE_CHARS).collect();
                format!("{}\n{text}", result.title)
            })
            .collect();
        let scores = match reranker.scores(query, &passages).await {
            Ok(scores) => scores,
            Err(error) => {
                tracing::warn!(error = %format!("{error:#}"), "the results were not reranked");
                return;
            }
        };
        // The places change and the scores stay with them, so that what follows still reads a falling list.
        let kept: Vec<f64> = results.iter().map(|result| result.score).collect();
        let mut order: Vec<(f64, SearchResult)> = scores.into_iter().zip(results.iter().cloned()).collect();
        order.sort_by(|left, right| right.0.total_cmp(&left.0));
        for ((place, (_, mut result)), score) in results.iter_mut().zip(order).zip(kept) {
            result.score = score;
            result.reasons.push("Placed by the reranking model".to_owned());
            *place = result;
        }
    }
}
