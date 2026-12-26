//! What CAIRN cannot see (V0.14.17): files that wait to be indexed, that could not be, or that were read only in part.

use super::atoms::EvidenceLedger;
use crate::agent::*;

/// The most files one note names.
const NAMED: usize = 5;
/// The most files looked at to choose them; more are said to be there.
const LOOKED_AT: i64 = 200;

fn why(failure: Option<&str>) -> String {
    match failure {
        Some(message) => format!("could not be indexed: {}", shorten(message, 160)),
        None => "waiting to be indexed".to_owned(),
    }
}

impl RepoMemoCore {
    /// The files a search does not see, those the query names first; empty when it sees them all. A closed folder's files are not
    /// named or counted.
    pub(in crate::agent) async fn unseen_note(&self, workspace_id: &str, query: &str) -> String {
        let Ok(mut files) = self.storage.files_not_searchable(workspace_id, LOOKED_AT).await else {
            return String::new();
        };
        let more = files.len() as i64 == LOOKED_AT;
        if files.is_empty() {
            return String::new();
        }
        // Without the list of closed folders nothing is named.
        let Ok(closed) = self.storage.closed_artifact_ids(workspace_id).await else {
            return String::new();
        };
        files.retain(|(id, ..)| !closed.contains(id));
        if files.is_empty() {
            return String::new();
        }
        let query = query.to_lowercase();
        let words: Vec<&str> = query
            .split_whitespace()
            .filter(|word| word.chars().count() > 3)
            .collect();
        files.sort_by_key(|(_, path, _)| {
            let path = path.to_lowercase();
            !words.iter().any(|word| path.contains(word))
        });
        let named = files
            .iter()
            .take(NAMED)
            .map(|(_, path, failure)| format!("{path} ({})", why(failure.as_deref())))
            .collect::<Vec<_>>();
        format!(
            "\n(Not searched, {}{} {}: {}{}.)",
            if more { "at least " } else { "" },
            files.len(),
            plural(files.len(), "file", "files"),
            named.join("; "),
            if files.len() > NAMED { "; and others" } else { "" }
        )
    }

    /// What was left out of the files these handles stand for, which the ledger keeps for the answer.
    pub(in crate::agent) async fn partly_read_note(&self, ledger: &mut EvidenceLedger, handles: &[String]) -> String {
        let mut ids: Vec<String> = handles
            .iter()
            .filter_map(|handle| ledger.get(handle))
            .map(|item| item.artifact_id.clone())
            .collect();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return String::new();
        }
        let files = self
            .storage
            .partly_read_files(ledger.workspace_id(), &ids)
            .await
            .unwrap_or_default();
        let mut note = String::new();
        for (id, path, left_out) in files {
            let said = format!("{path} was read in part. {}", shorten(&left_out.join(" "), 400));
            note.push_str(&format!("\n({said})"));
            ledger.note_partly_read(&id, said);
        }
        note
    }

    /// Why a file has no text to read.
    pub(in crate::agent) async fn why_no_text(&self, file: &ArtifactSummary) -> String {
        if file.indexed_at.is_none() {
            let failures = self
                .storage
                .list_index_failures(&file.workspace_id)
                .await
                .unwrap_or_default();
            let failure = failures.iter().find(|failure| failure.artifact_id == file.id);
            return format!("it is {}.", why(failure.map(|failure| failure.message.as_str())))
                .replace("it is could", "it could");
        }
        let id = std::slice::from_ref(&file.id);
        match self
            .storage
            .partly_read_files(&file.workspace_id, id)
            .await
            .unwrap_or_default()
            .first()
        {
            Some((_, _, left_out)) => left_out.join(" "),
            None => "it holds none, or only an image.".to_owned(),
        }
    }
}
