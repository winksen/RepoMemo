//! What a local speech program wrote for a recording (V0.14.155): VTT or SRT cues, kept as passages that say their time.

use repomemo_domain::{ArtifactSummary, Chunk};
use serde_json::json;

use crate::{content_hash, estimate_tokens};

/// A passage holds about this many characters of speech, so its time stays near what it says.
const PASSAGE_CHARS: usize = 400;

/// `(seconds, text)` of each cue.
fn cues(source: &str) -> Vec<(u64, String)> {
    let source = source.replace('\r', "");
    source
        .split("\n\n")
        .filter_map(|block| {
            let mut lines = block.lines().skip_while(|line| !line.contains("-->"));
            let start = lines.next()?.split("-->").next()?.trim();
            let at = start
                .split(['.', ','])
                .next()?
                .split(':')
                .try_fold(0_u64, |total, part| {
                    part.parse::<u64>().ok().map(|part| total * 60 + part)
                })?;
            let text = lines.collect::<Vec<_>>().join(" ").trim().to_owned();
            (!text.is_empty()).then_some((at, text))
        })
        .collect()
}

/// The passages of a transcript, each headed `At h:mm:ss`; none when the program wrote no cue.
pub fn transcript_passages(summary: &ArtifactSummary, source: &str) -> Vec<Chunk> {
    let mut passages: Vec<(u64, String)> = Vec::new();
    for (at, text) in cues(source) {
        match passages.last_mut() {
            Some((_, kept)) if kept.len() + text.len() < PASSAGE_CHARS => {
                kept.push(' ');
                kept.push_str(&text);
            }
            _ => passages.push((at, text)),
        }
    }
    passages
        .into_iter()
        .zip(0_i64..)
        .map(|((at, text), chunk_index)| Chunk {
            id: String::new(),
            artifact_id: summary.id.clone(),
            workspace_id: summary.workspace_id.clone(),
            chunk_index,
            token_count: Some(estimate_tokens(&text)),
            start_line: None,
            end_line: None,
            heading_path: Some(format!("At {}:{:02}:{:02}", at / 3600, at / 60 % 60, at % 60)),
            content_hash: content_hash(text.as_bytes()),
            embedding_status: "not_configured".to_owned(),
            metadata: json!({ "source_path": summary.path, "representation": "transcript" }),
            text,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cue_times_of_vtt_and_srt() {
        let source = "WEBVTT\n\n00:05.000 --> 00:07.000\nWe ship Friday\n\n2\n01:00:01,500 --> 01:00:03,000\nAgreed";
        assert_eq!(
            cues(source),
            [(5, "We ship Friday".to_owned()), (3601, "Agreed".to_owned())]
        );
    }
}
