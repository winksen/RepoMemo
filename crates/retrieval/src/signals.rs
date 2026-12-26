//! What places a result beside how well its words match (V0.14.93 and after).

use super::*;
use repomemo_storage::Standing;

/// A file an approved memory card cites, and one that three other files or more link to.
const CITED: f64 = 1.06;
const LINKED: f64 = 1.03;
const LINKED_OFTEN: i64 = 3;
/// Files in these states, when a search asks for them.
const LOWERED: [(&str, f64); 3] = [("needs_review", 0.95), ("outdated", 0.8), ("superseded", 0.7)];
/// Every word of the query within a sentence's reach, and side by side.
const NEAR: f64 = 1.05;
const BESIDE: f64 = 1.1;
/// The most of the first ten results that come from one folder when others match as well, and how well that is.
const OF_ONE_FOLDER: usize = 5;
const AS_WELL: f64 = 0.8;
const FIRST_PAGE: usize = 10;

/// Puts results in the order of their scores, none above 1.
fn settle(results: &mut [SearchResult]) {
    let best = results.iter().map(|result| result.score).fold(1.0_f64, f64::max);
    for result in results.iter_mut() {
        result.score /= best;
    }
    results.sort_by(|left, right| right.score.total_cmp(&left.score));
}

/// How many words apart the query's words are at their closest in a text; nothing when one is not there.
fn shortest_span(words: &[String], text: &str) -> Option<usize> {
    let lower = text.to_lowercase();
    let mut last: Vec<Option<usize>> = vec![None; words.len()];
    let mut shortest = None;
    let said = lower
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty());
    for (at, word) in said.enumerate() {
        for (place, asked) in last.iter_mut().zip(words) {
            if word.starts_with(asked.as_str()) {
                *place = Some(at);
            }
        }
        if let Some(first) = last.iter().copied().min().flatten() {
            shortest = Some(shortest.unwrap_or(usize::MAX).min(at - first + 1));
        }
    }
    shortest
}

/// The words of a query that carry a meaning, each without its last letters, which its other endings change.
fn beginnings(query: &str) -> Vec<String> {
    let lower = said(query).to_lowercase();
    let words = lower.split(|letter: char| !letter.is_alphanumeric());
    let mut kept: Vec<String> = words
        .filter(|word| !word.is_empty() && !STOPWORDS.contains(word))
        .map(|word| {
            let letters = word.chars().count();
            word.chars()
                .take(
                    letters
                        - match letters {
                            0..=5 => 0,
                            6 => 2,
                            _ => 3,
                        },
                )
                .collect()
        })
        .collect();
    kept.sort();
    kept.dedup();
    kept
}

/// Raises the passages where the words of the query are close to each other (V0.14.94).
pub(crate) fn raise_near(query: &str, texts: &HashMap<String, String>, results: &mut [SearchResult]) {
    let words = beginnings(query);
    if words.len() < 2 {
        return;
    }
    for result in results.iter_mut() {
        let span = texts.get(&result.chunk_id).and_then(|text| shortest_span(&words, text));
        let factor = match span {
            Some(span) if span <= words.len() + 1 => BESIDE,
            Some(span) if span <= words.len() * 5 => NEAR,
            _ => continue,
        };
        result.score *= factor;
    }
    settle(results);
}

/// Keeps the best passage of each file, with how many others matched (V0.14.95).
pub(crate) fn one_per_file(results: Vec<SearchResult>) -> Vec<SearchResult> {
    let mut files: Vec<SearchResult> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    for result in results {
        match places.get(&result.artifact_id) {
            Some(at) => files[*at].more_in_file += 1,
            None => {
                places.insert(result.artifact_id.clone(), files.len());
                files.push(result);
            }
        }
    }
    files
}

/// Lets other folders onto the first page when they match nearly as well as the one that fills it.
pub(crate) fn several_folders(mut results: Vec<SearchResult>) -> Vec<SearchResult> {
    let folder = |result: &SearchResult| result.path.rsplit_once('/').map(|(folder, _)| folder.to_owned());
    let mut page: Vec<SearchResult> = Vec::new();
    while page.len() < FIRST_PAGE && !results.is_empty() {
        let next = folder(&results[0]);
        let taken = page.iter().filter(|result| folder(result) == next).count();
        let mut at = 0;
        if next.is_some() && taken >= OF_ONE_FOLDER {
            let enough = results[0].score * AS_WELL;
            let other = results
                .iter()
                .position(|result| folder(result) != next && result.score >= enough);
            at = other.unwrap_or(0);
        }
        page.push(results.remove(at));
    }
    page.extend(results);
    page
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

    #[test]
    fn words_in_one_sentence_beat_words_far_apart() {
        let far = format!("The retries begin. {} A policy ends.", "Then more. ".repeat(20));
        let texts = HashMap::from([
            ("far-1".to_owned(), far),
            ("near-1".to_owned(), "Our policy for each retry is short.".to_owned()),
        ]);
        let mut results = [hit("far", 0.5), hit("near", 0.49)];
        raise_near("retry policies", &texts, &mut results);
        assert_eq!(order(&results), ["near", "far"]);
    }

    #[test]
    fn one_file_takes_one_place_and_one_folder_half_a_page() {
        let files = one_per_file(vec![hit("a", 0.9), hit("a", 0.8), hit("b", 0.7), hit("a", 0.6)]);
        assert_eq!((order(&files), files[0].more_in_file), (vec!["a", "b"], 2));
        let mut results: Vec<SearchResult> = (0..9).map(|at| hit(&format!("one/{at}"), 0.9)).collect();
        results.extend([hit("two/a", 0.85), hit("three/a", 0.2)]);
        let results = several_folders(results);
        assert_eq!(results[5].artifact_id, "two/a");
        assert_eq!(results[10].artifact_id, "three/a");
    }
}
