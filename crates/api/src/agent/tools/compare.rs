//! Two documents compared clause by clause (V0.14.164): the pairing is worked out here, so that no changed clause is left to
//! the model to notice, and each side is a passage it can cite.

use std::collections::BTreeSet;

use crate::agent::run::arg_text;
use crate::agent::tools::atoms::{bounded, EvidenceKind, EvidenceLedger, ToolOutput, TOOL_OUTPUT_CHARS};
use crate::agent::*;
use crate::provenance::{quote_untrusted, untrusted_label};

/// Two clauses with at least this share of their words in common are the same one, changed.
const SAME_CLAUSE: f64 = 0.4;
/// The most clauses read from one file, and the most characters of one shown.
const CLAUSES: usize = 600;
const CLAUSE_CHARS: usize = 400;

/// One clause or paragraph of a file, with the passage it is in.
pub(super) struct Clause {
    pub text: String,
    pub chunk: usize,
}

/// Cuts passages at blank lines and before numbered clauses; a repeat from overlapping passages is dropped.
pub(super) fn clauses(passages: &[&str]) -> Vec<Clause> {
    let numbered = |line: &str| {
        let rest = line.trim_start_matches(|letter: char| letter.is_ascii_digit() || letter == '.');
        rest.len() < line.len()
            && line.starts_with(|letter: char| letter.is_ascii_digit())
            && rest.starts_with([' ', ')'])
    };
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (chunk, passage) in passages.iter().enumerate() {
        let mut current = String::new();
        for line in passage.lines().map(str::trim).chain([""]) {
            if (line.is_empty() || numbered(line)) && !current.is_empty() {
                let text = std::mem::take(&mut current);
                if found.len() < CLAUSES && seen.insert(text.to_lowercase()) {
                    found.push(Clause { text, chunk });
                }
            }
            if !line.is_empty() {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(line);
            }
        }
    }
    found
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The clauses that differ: a changed pair, or one only the first or only the second has.
pub(super) fn differences(first: &[Clause], second: &[Clause]) -> Vec<(Option<usize>, Option<usize>)> {
    let same: BTreeSet<String> = second.iter().map(|clause| clause.text.to_lowercase()).collect();
    let kept: BTreeSet<String> = first.iter().map(|clause| clause.text.to_lowercase()).collect();
    let mut open: Vec<(usize, BTreeSet<String>)> = second
        .iter()
        .enumerate()
        .filter(|(_, clause)| !kept.contains(&clause.text.to_lowercase()))
        .map(|(at, clause)| (at, words(&clause.text)))
        .collect();
    let mut found = Vec::new();
    for (at, clause) in first.iter().enumerate() {
        if same.contains(&clause.text.to_lowercase()) {
            continue;
        }
        let mine = words(&clause.text);
        let closest = open
            .iter()
            .enumerate()
            .map(|(position, (_, other))| {
                let common = mine.intersection(other).count() as f64;
                (position, common / mine.union(other).count().max(1) as f64)
            })
            .max_by(|left, right| left.1.total_cmp(&right.1))
            .filter(|(_, share)| *share >= SAME_CLAUSE);
        found.push((Some(at), closest.map(|(position, _)| open.remove(position).0)));
    }
    found.extend(open.into_iter().map(|(at, _)| (None, Some(at))));
    found
}

impl RepoMemoCore {
    /// What differs between two files, each side of each difference with a handle.
    pub(in crate::agent) async fn tool_compare_documents(
        &self,
        ledger: &mut EvidenceLedger,
        arguments: &serde_json::Value,
    ) -> Result<ToolOutput> {
        let mut sides = Vec::new();
        for key in ["first", "second"] {
            let summary = match self.tool_file(ledger, &arg_text(arguments, key)).await? {
                Ok(summary) => summary,
                Err(problem) => return Ok(ToolOutput::text(problem)),
            };
            let chunks = self.storage.list_chunks_for_artifact(&summary.id).await?;
            if chunks.is_empty() {
                return Ok(ToolOutput::text(format!("{} has no text to compare.", summary.path)));
            }
            let texts: Vec<&str> = chunks.iter().map(|chunk| chunk.text.as_str()).collect();
            let found = clauses(&texts);
            sides.push((summary, chunks, found));
        }
        let changed = differences(&sides[0].2, &sides[1].2);
        let cut = match sides.iter().any(|side| side.2.len() == CLAUSES) {
            true => format!(" Only the first {CLAUSES} clauses of a file were compared; say so."),
            false => String::new(),
        };
        if changed.is_empty() {
            return Ok(ToolOutput::text(format!(
                "The two files say the same, clause for clause.{cut}"
            )));
        }
        let mut handles = Vec::new();
        let mut lines = vec![format!(
            "{} {} between {} (first) and {} (second):{cut}",
            changed.len(),
            plural(changed.len(), "difference", "differences"),
            sides[0].0.path,
            sides[1].0.path
        )];
        for (first, second) in changed {
            let mut said = Vec::new();
            for (side, at) in [first, second].into_iter().enumerate() {
                let (summary, chunks, found) = &sides[side];
                let name = if side == 0 { "first" } else { "second" };
                let Some(clause) = at.map(|at| &found[at]) else {
                    said.push(format!("{name}: not there"));
                    continue;
                };
                let chunk = &chunks[clause.chunk];
                let lifecycle = self.storage.get_artifact_lifecycle(&summary.id).await;
                let state = lifecycle.map_or_else(|_| "active".to_owned(), |found| found.status);
                let handle = ledger.handle_for(
                    EvidenceKind::Passage,
                    &summary.id,
                    Some(&chunk.id),
                    &summary.title,
                    &summary.path,
                    Some(state.as_str()),
                );
                let text = shorten(&clause.text, CLAUSE_CHARS);
                let text = match untrusted_label(&summary.artifact_type, &summary.path) {
                    Some(label) => {
                        ledger.mark_untrusted(&handle, label);
                        quote_untrusted(label, &text)
                    }
                    None => text,
                };
                said.push(format!("{name} [{handle}]: {text}"));
                handles.push(handle);
            }
            lines.push(format!("- {}", said.join(" | ")));
        }
        Ok(ToolOutput {
            for_model: bounded(&lines, TOOL_OUTPUT_CHARS * 2),
            handles,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_added_and_removed_clauses_are_named() {
        let first = clauses(&["1. The term is two years.\n2. Notice is thirty days.\n3. Governed by Swiss law."]);
        let second = clauses(&["1. The term is three years.\n2. Notice is thirty days.\n\nFees are due monthly."]);
        assert_eq!(
            differences(&first, &second),
            [(Some(0), Some(0)), (Some(2), None), (None, Some(2))]
        );
    }
}
