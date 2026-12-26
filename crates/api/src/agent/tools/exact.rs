//! A text exactly as it is written, in every place that holds it (V0.14.14): an error code, a setting, a reference.

use super::atoms::{quote_untrusted, EvidenceKind, EvidenceLedger, ToolOutput, TOOL_OUTPUT_CHARS};
use super::part::numbered_lines;
use crate::agent::*;
use crate::provenance::untrusted_label;

/// The most passages one call reads; more are said to be there.
const PASSAGES_READ: i64 = 2_000;
/// The most lines shown of one file, so that one log does not hide the others.
const LINES_OF_A_FILE: usize = 3;
const LINE_CHARS: usize = 200;

impl RepoMemoCore {
    /// The files that hold a text as it is written, signs and capitals included, with how often and on which lines.
    pub(in crate::agent) async fn tool_find_text(&self, ledger: &mut EvidenceLedger, text: &str) -> Result<ToolOutput> {
        let text = text.trim();
        if text.chars().count() < 2 || text.contains('\n') {
            return Ok(ToolOutput::text(
                "Give the text to find, at least two characters on one line.",
            ));
        }
        let workspace_id = ledger.workspace_id().to_owned();
        let passages = self.storage.chunks_holding(&workspace_id, text, PASSAGES_READ).await?;
        let more = passages.len() as i64 == PASSAGES_READ;
        // Only files CAIRN may read are counted, and named.
        let files: std::collections::HashMap<String, ArtifactSummary> = self
            .cairn_artifacts(&workspace_id)
            .await?
            .into_iter()
            .map(|file| (file.id.clone(), file))
            .collect();
        let states = self
            .storage
            .workspace_lifecycle_states(&workspace_id)
            .await
            .unwrap_or_default();
        let mut found: Vec<(&ArtifactSummary, usize, Vec<String>)> = Vec::new();
        let mut handles = Vec::new();
        let mut room = TOOL_OUTPUT_CHARS - 400;
        for passage in &passages {
            let Some(file) = files.get(&passage.artifact_id) else {
                continue;
            };
            let state = states.get(&file.id).map_or("active", |(state, _)| state.as_str());
            let top = if passage.text.starts_with("Sheet: ") { 2 } else { 0 };
            let (repeated, lines) = numbered_lines(passage, top).unwrap_or_else(|| {
                // The numbers cannot be told, so each line stands at the start of its passage.
                let start = passage.start_line.unwrap_or(0);
                (0, passage.text.split('\n').map(|line| (start, line)).collect())
            });
            for (number, line) in lines.into_iter().skip(repeated) {
                let times = line.matches(text).count();
                if times == 0 {
                    continue;
                }
                if found.last().is_none_or(|(last, ..)| last.id != file.id) {
                    found.push((file, 0, Vec::new()));
                }
                let (_, places, shown) = found.last_mut().unwrap();
                *places += times;
                let line = around(line, text);
                if shown.len() == LINES_OF_A_FILE || line.chars().count() + file.path.len() + 40 > room {
                    continue;
                }
                room -= line.chars().count() + file.path.len() + 40;
                let handle = ledger.handle_for(
                    EvidenceKind::Passage,
                    &file.id,
                    Some(&passage.id),
                    &file.title,
                    &file.path,
                    Some(state),
                );
                ledger.set_lines(&handle, passage.start_line, passage.end_line);
                let line = match untrusted_label(&file.artifact_type, &file.path) {
                    Some(label) => {
                        ledger.mark_untrusted(&handle, label);
                        room = room.saturating_sub(150);
                        quote_untrusted(label, &line)
                    }
                    None => line,
                };
                shown.push(format!("  [{handle}] line {number}: {line}"));
                if !handles.contains(&handle) {
                    handles.push(handle);
                }
            }
        }
        if found.is_empty() {
            return Ok(ToolOutput::text(format!(
                "No file holds \"{text}\" written like that. Use search_evidence to search by words or meaning.{}",
                self.unseen_note(&workspace_id, "").await
            )));
        }
        let places: usize = found.iter().map(|(_, places, _)| places).sum();
        let mut lines = vec![format!(
            "\"{text}\" is in {}{} {} at {places} {}:",
            if more { "at least " } else { "" },
            found.len(),
            plural(found.len(), "file", "files"),
            plural(places, "place", "places"),
        )];
        let named = found.iter().filter(|(_, _, shown)| !shown.is_empty()).count();
        for (file, places, shown) in found.iter().filter(|(_, _, shown)| !shown.is_empty()) {
            lines.push(format!("{} ({places})", file.path));
            lines.extend(shown.iter().cloned());
        }
        if named < found.len() {
            lines.push(format!("… {} more files", found.len() - named));
        }
        let mut for_model = lines.join("\n");
        for_model.push_str(&self.partly_read_note(ledger, &handles).await);
        for_model.push_str(&self.unseen_note(&workspace_id, "").await);
        Ok(ToolOutput { for_model, handles })
    }
}

impl RepoMemoCore {
    /// The files that name a symbol as a whole word outside its definitions, those that name it most first (V0.14.69).
    // shortcut: goes by the name alone, so two symbols of one name share their usages; upgrade when calls are resolved.
    pub async fn symbol_usages(&self, workspace_id: &str, name: &str) -> Result<Vec<repomemo_domain::SymbolUsage>> {
        // `Crane::load` and `GET /cranes` are written `load` and `/cranes` where they are used.
        let name = name.trim().rsplit(' ').next().unwrap_or_default();
        let name = name.rsplit("::").next().unwrap_or(name);
        if name.chars().count() < 2 {
            return Ok(Vec::new());
        }
        let defined = self.storage.search_symbols(workspace_id, name, 100).await?;
        let defined: std::collections::HashSet<(&str, i64)> = defined
            .iter()
            .filter(|hit| hit.symbol.name.rsplit("::").next() == Some(name))
            .filter_map(|hit| Some((hit.symbol.artifact_id.as_str(), hit.symbol.start_line?)))
            .collect();
        let of_word = |letter: char| letter.is_alphanumeric() || letter == '_';
        let times = |line: &str| {
            let whole = |at: &usize| !line[..*at].ends_with(of_word) && !line[at + name.len()..].starts_with(of_word);
            line.match_indices(name).map(|(at, _)| at).filter(whole).count()
        };
        let mut found: Vec<repomemo_domain::SymbolUsage> = Vec::new();
        for passage in self.storage.chunks_holding(workspace_id, name, PASSAGES_READ).await? {
            let Some((_, lines)) = numbered_lines(&passage, 0) else {
                continue;
            };
            for (line, text) in lines {
                let places = times(text) as i64;
                if places == 0 || defined.contains(&(passage.artifact_id.as_str(), line)) {
                    continue;
                }
                if found.last().is_none_or(|file| file.artifact_id != passage.artifact_id) {
                    let file = self.storage.get_artifact_summary(&passage.artifact_id).await?;
                    found.push(repomemo_domain::SymbolUsage {
                        artifact_id: file.id,
                        title: file.title,
                        path: file.path,
                        places: 0,
                        lines: Vec::new(),
                    });
                }
                let file = found.last_mut().unwrap();
                file.places += places;
                if file.lines.len() < LINES_OF_A_FILE {
                    let text = around(text, name);
                    file.lines.push(repomemo_domain::SymbolUsageLine { line, text });
                }
            }
        }
        found.sort_by_key(|file| -file.places);
        found.truncate(100);
        Ok(found)
    }
}

/// The line, or when it is long the part of it around the text.
fn around(line: &str, text: &str) -> String {
    let line = line.trim();
    let characters = line.chars().count();
    if characters <= LINE_CHARS {
        return line.to_owned();
    }
    let at = line.find(text).map_or(0, |at| line[..at].chars().count());
    let from = at.saturating_sub(LINE_CHARS / 3).min(characters - LINE_CHARS);
    format!("…{}…", line.chars().skip(from).take(LINE_CHARS).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_code_or_a_setting_is_found_as_it_is_written_in_every_file() {
        let data_dir = std::env::temp_dir().join(format!("repomemo-exact-{}", std::process::id()));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Exact".to_owned()).await.unwrap().id;
        let long = format!("{} E-1042/b {}", "before ".repeat(60), "after ".repeat(60));
        let files = [
            (
                "errors",
                "# Errors\n\nE-1042/b means late.\nSee E-1042/b and E-1042/c.\n".to_owned(),
            ),
            ("env", "REPOMEMO_AI_PROXY=http://proxy\n".to_owned()),
            ("log", long),
            ("closed", "E-1042/b is private.\n".to_owned()),
        ];
        let mut ids = Vec::new();
        for (name, text) in files {
            let file = core
                .import_text(workspace.clone(), name.to_owned(), text, None)
                .await
                .unwrap();
            core.index_artifact(file.id.clone()).await.unwrap();
            ids.push(file.id);
        }
        let folder = core
            .storage
            .create_folder(&workspace, None, "Vault", None)
            .await
            .unwrap();
        core.storage
            .set_artifact_folder(&ids[3], Some(&folder.id))
            .await
            .unwrap();
        let policy = json!({ "guardrails": { "closed_folder_ids": [folder.id] } });
        let policy: repomemo_storage::WorkspaceCairnPolicy = serde_json::from_value(policy).unwrap();
        core.storage
            .save_workspace_cairn_settings(&workspace, 0, &policy, None)
            .await
            .unwrap();

        let mut ledger = EvidenceLedger::new(&workspace);
        let code = core.tool_find_text(&mut ledger, "E-1042/b").await.unwrap();
        assert!(
            code.for_model.contains("is in 2 files at 3 places"),
            "{}",
            code.for_model
        );
        assert!(
            code.for_model.contains("line 3: E-1042/b means late."),
            "{}",
            code.for_model
        );
        assert!(
            !code.for_model.contains("private"),
            "a closed folder is neither shown nor counted"
        );
        assert!(
            code.for_model.chars().count() < 700,
            "a long line is cut around the text"
        );
        assert_eq!(code.handles.len(), 2);
        let setting = core.tool_find_text(&mut ledger, "REPOMEMO_AI_PROXY=").await.unwrap();
        assert!(
            setting.for_model.contains("in 1 file at 1 place:"),
            "{}",
            setting.for_model
        );
        let other = core.tool_find_text(&mut ledger, "repomemo_ai_proxy").await.unwrap();
        assert!(other.for_model.contains("No file holds"), "{}", other.for_model);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}
