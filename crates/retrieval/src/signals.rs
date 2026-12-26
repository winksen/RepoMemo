//! What places a result beside how well its words match (V0.14.93 and after).

use super::*;
use repomemo_storage::Standing;

/// A file an approved memory card cites, and one that three other files or more link to.
const CITED: f64 = 1.06;
const LINKED: f64 = 1.03;
const LINKED_OFTEN: i64 = 3;
/// Files in these states, when a search asks for them.
const LOWERED: [(&str, f64); 3] = [("needs_review", 0.95), ("outdated", 0.8), ("superseded", 0.7)];

/// Puts results in the order of their scores, none above 1.
fn settle(results: &mut [SearchResult]) {
    let best = results.iter().map(|result| result.score).fold(1.0_f64, f64::max);
    for result in results.iter_mut() {
        result.score /= best;
    }
    results.sort_by(|left, right| right.score.total_cmp(&left.score));
}

/// What the standing of a file makes of its passages.
fn standing_factor(standing: &Standing) -> f64 {
    let mut factor = if standing.cited > 0 { CITED } else { 1.0 };
    if standing.linked >= LINKED_OFTEN {
        factor *= LINKED;
    }
    let lowered = LOWERED
        .iter()
        .find(|(status, _)| standing.status.as_deref() == Some(status));
    factor * lowered.map_or(1.0, |(_, lower)| *lower)
}

/// Weighs results by what the workspace says of their files, and puts a file before the version it replaced.
fn weigh(results: &mut [SearchResult], standings: &HashMap<String, Standing>) {
    for result in results.iter_mut() {
        if let Some(standing) = standings.get(&result.artifact_id) {
            result.score *= standing_factor(standing);
        }
    }
    settle(results);
    for at in 0..results.len() {
        let newer = standings
            .get(&results[at].artifact_id)
            .and_then(|standing| standing.superseded_by.as_ref());
        let Some(newer) = newer else { continue };
        let later = results[at..].iter().position(|result| result.artifact_id == *newer);
        if let Some(later) = later {
            let scores: Vec<f64> = results[at..=at + later].iter().map(|result| result.score).collect();
            results[at..=at + later].rotate_right(1);
            for (result, score) in results[at..].iter_mut().zip(scores) {
                result.score = score;
            }
        }
    }
}

impl RetrievalService {
    /// Raises the files the workspace relies on, lowers those it doubts (V0.14.93).
    pub(crate) async fn weigh_standing(&self, workspace_id: &str, results: &mut [SearchResult]) {
        let mut files: Vec<(String, String, String)> = results
            .iter()
            .map(|result| (result.artifact_id.clone(), result.path.clone(), result.title.clone()))
            .collect();
        files.sort();
        files.dedup();
        if let Ok(standings) = self.storage.standings(workspace_id, &files).await {
            weigh(results, &standings);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(file: &str, score: f64) -> SearchResult {
        serde_json::from_value(serde_json::json!({
            "artifact_id": file, "chunk_id": format!("{file}-1"), "title": file, "path": file, "artifact_type": "note",
            "snippet": "", "score": score, "source_name": "", "match_kind": "keyword",
        }))
        .unwrap()
    }

    fn order(results: &[SearchResult]) -> Vec<&str> {
        results.iter().map(|result| result.artifact_id.as_str()).collect()
    }

    #[test]
    fn what_is_relied_on_rises_and_the_current_version_comes_first() {
        let stands = |cited, status: &str, superseded_by: Option<&str>| Standing {
            cited,
            linked: 0,
            status: Some(status.to_owned()),
            superseded_by: superseded_by.map(str::to_owned),
        };
        let standings = HashMap::from([
            ("cited".to_owned(), stands(2, "active", None)),
            ("doubted".to_owned(), stands(0, "needs_review", None)),
            ("old".to_owned(), stands(0, "superseded", Some("new"))),
        ]);
        let mut close = [hit("doubted", 0.5), hit("plain", 0.49), hit("cited", 0.48)];
        weigh(&mut close, &standings);
        assert_eq!(order(&close), ["cited", "plain", "doubted"]);
        let mut versions = [hit("old", 1.0), hit("other", 0.5), hit("new", 0.1)];
        weigh(&mut versions, &standings);
        assert_eq!(order(&versions), ["new", "old", "other"]);
        assert!(versions.windows(2).all(|pair| pair[0].score >= pair[1].score));
    }
}
