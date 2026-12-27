//! The loop's read atoms (V0.9.38): small tools a model can chain, each returning bounded text whose passages and files carry
//! run-local evidence handles (`E1`, `E2`, …). The model sees handles and never database ids; a handle means the same thing for
//! the whole run. Nothing here changes anything, and everything is limited to the one workspace of the run by the storage
//! calls themselves: another workspace's files, and files of a quarantined connector, are never returned.

use crate::agent::run::{arg_list, arg_number, arg_text};
use crate::agent::tools::find::CLOSEST_SHOWN;
use crate::agent::tools::part::{choose_part, outline, parse_part, Part, PART_FORMS};
use crate::agent::*;
use crate::provenance::{kind_label, whole_passage, without_blank_ends, Origin};

/// The most connections or definitions a tool lists.
const RELATED_MAX: usize = 30;

/// How the other end of a connection stands to the file, in words.
fn connection_phrase(connection: &repomemo_domain::Connection) -> &'static str {
    let from = connection.direction == "from";
    match connection.relation.as_str() {
        "cites" if from => "cites this file",
        "cites" => "is cited by this file",
        "links_to" if from => "links to this file",
        "links_to" => "is linked from this file",
        "mentions" if from => "names this file",
        "mentions" => "is named by this file",
        "superseded_by" if from => "was replaced by this file",
        "superseded_by" => "replaces this file",
        "references" if from => "refers to this file",
        "references" => "is referred to by this file",
        "amends" if from => "amends this file",
        "amends" => "is amended here",
        "depends_on" if from => "depends on this file",
        "depends_on" => "is depended on here",
        "implements" if from => "implements this file",
        "implements" => "is implemented here",
        "decides" if from => "decides this file",
        "decides" => "is decided here",
        "contradicts" if from => "contradicts this file",
        "contradicts" => "is contradicted here",
        "see_also" if from => "points to this file",
        "see_also" => "is pointed to here",
        _ => "is related to this file",
    }
}

/// The most characters one tool result gives the model.
pub(in crate::agent) const TOOL_OUTPUT_CHARS: usize = 6_000;
/// The filters of a search that name something other than its words, its kind or its folder.
const SEARCH_FILTERS: [&str; 6] = ["after", "before", "source", "language", "state", "decision"];
/// Fewer passages than this is little: the result says how to look again (V0.14.160).
const LITTLE_FOUND: usize = 3;
/// What a thin search asks for next; the run's step limit bounds how often it is followed.
const LOOK_AGAIN: &str = "Before you answer that it is not there, search again differently: other words for the same thing or in the files' other language, the name of the person, project, product or file it concerns (also one a passage above mentions), or fewer filters. find_text looks for an exact identifier and list_files for a file by name.";
/// The most passages one search returns.
pub(in crate::agent) const EVIDENCE_SEARCH_MAX: usize = 12;
/// The most chunks one page of a file holds.
pub(in crate::agent) const READ_FILE_CHUNKS_MAX: usize = 6;
/// The most files one listing names.
pub(in crate::agent) const LIST_FILES_MAX: usize = 40;
/// The most earlier exchanges one chat search returns, and the most files each names.
pub(in crate::agent) const CHAT_HITS_MAX: i64 = 5;
const CHAT_FILES_MAX: usize = 5;
/// A passage is cut to this many characters in a result, except the best ones, which come whole.
const PASSAGE_CHARS: usize = 600;
/// The most one search returns: the best passages whole, the text around them and a short line for the rest.
const SEARCH_OUTPUT_CHARS: usize = 12_000;
/// How many of the best passages of a search come whole and with the text around them, and how much of each side.
const NEIGHBOUR_PASSAGES: usize = 3;
const NEIGHBOUR_CHARS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::agent) enum EvidenceKind {
    /// A passage of a file: one chunk.
    Passage,
    /// A file as a whole, named without reading it.
    File,
}

pub(in crate::agent) use crate::provenance::{quote_untrusted, untrusted_label};

/// One thing a tool showed the model, and what its handle stands for.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::agent) struct EvidenceItem {
    pub handle: String,
    pub kind: EvidenceKind,
    pub artifact_id: String,
    pub chunk_id: Option<String>,
    pub workspace_id: String,
    pub title: String,
    pub path: String,
    /// `verified`, `needs_review`, `outdated` and so on; `active` when the file was never reviewed.
    pub lifecycle_state: Option<String>,
    /// Where in its file the passage is: a page, a slide, the headings above it.
    pub locator: Option<String>,
    /// What kind of untrusted content this is ("an issue"), when it is (V0.9.42).
    pub untrusted: Option<String>,
    /// The lines of the passage, when it has them.
    pub start_line: Option<i64>,
    pub end_line: Option<i64>,
}

/// The handles of one run. The same passage or file is given the same handle each time a tool returns it.
pub(in crate::agent) struct EvidenceLedger {
    workspace_id: String,
    items: Vec<EvidenceItem>,
    /// The memory cards the run was given, with handles `M1`, `M2`, … (V0.9.50).
    cards: Vec<(String, repomemo_domain::MemoryCardSummary)>,
    /// The organization's knowledge workspace whose memory cards and playbooks the run may use (V0.9.110).
    knowledge_workspace: Option<String>,
    /// The files it was given that were read only in part, with what was left out (V0.14.17).
    partly_read: Vec<(String, String)>,
    /// The reading model's window in tokens, when the run knows it (V0.14.162).
    pub(in crate::agent) window_tokens: Option<u32>,
}

/// How many passages, and how many characters of them, one search gives a model with this window: a passage per 2,000
/// tokens between 3 and the most, and about a quarter of the window.
fn search_room(window_tokens: Option<u32>) -> (usize, usize) {
    match window_tokens {
        Some(tokens) => (
            (tokens as usize / 2_000).clamp(3, EVIDENCE_SEARCH_MAX),
            (tokens as usize).clamp(2_000, SEARCH_OUTPUT_CHARS),
        ),
        None => (EVIDENCE_SEARCH_MAX, SEARCH_OUTPUT_CHARS),
    }
}

impl EvidenceLedger {
    pub fn new(workspace_id: &str) -> Self {
        Self {
            workspace_id: workspace_id.to_owned(),
            items: Vec::new(),
            cards: Vec::new(),
            knowledge_workspace: None,
            partly_read: Vec::new(),
            window_tokens: None,
        }
    }

    pub fn note_partly_read(&mut self, artifact_id: &str, left_out: String) {
        if self.partly_read(artifact_id).is_none() {
            self.partly_read.push((artifact_id.to_owned(), left_out));
        }
    }

    /// What was left out of a file the run was given, when it was read only in part.
    pub fn partly_read(&self, artifact_id: &str) -> Option<&str> {
        let mut known = self.partly_read.iter();
        known
            .find(|(id, _)| id == artifact_id)
            .map(|(_, left_out)| left_out.as_str())
    }

    pub fn set_knowledge_workspace(&mut self, workspace_id: Option<String>) {
        self.knowledge_workspace = workspace_id;
    }

    pub fn knowledge_workspace(&self) -> Option<&str> {
        self.knowledge_workspace.as_deref()
    }

    pub fn workspace_id(&self) -> &str {
        &self.workspace_id
    }

    /// Everything shown so far, in handle order.
    pub fn items(&self) -> &[EvidenceItem] {
        &self.items
    }

    /// The item a handle stands for, as the model wrote it (`E3`, `e3` and `[E3]` are the same).
    pub fn get(&self, handle: &str) -> Option<&EvidenceItem> {
        let wanted = handle.trim().trim_matches(['[', ']']).to_ascii_uppercase();
        self.items.iter().find(|item| item.handle == wanted)
    }

    /// The handle for a passage or file, new the first time and the same afterwards.
    pub fn handle_for(
        &mut self,
        kind: EvidenceKind,
        artifact_id: &str,
        chunk_id: Option<&str>,
        title: &str,
        path: &str,
        lifecycle_state: Option<&str>,
    ) -> String {
        if let Some(found) = self
            .items
            .iter()
            .find(|item| item.artifact_id == artifact_id && item.chunk_id.as_deref() == chunk_id)
        {
            return found.handle.clone();
        }
        let handle = format!("E{}", self.items.len() + 1);
        self.items.push(EvidenceItem {
            handle: handle.clone(),
            kind,
            artifact_id: artifact_id.to_owned(),
            chunk_id: chunk_id.map(str::to_owned),
            workspace_id: self.workspace_id.clone(),
            title: title.to_owned(),
            path: path.to_owned(),
            lifecycle_state: lifecycle_state.map(str::to_owned),
            locator: None,
            untrusted: None,
            start_line: None,
            end_line: None,
        });
        handle
    }

    /// Marks the item a handle stands for as untrusted content.
    pub fn mark_untrusted(&mut self, handle: &str, label: &str) {
        if let Some(item) = self.items.iter_mut().find(|item| item.handle == handle) {
            item.untrusted = Some(label.to_owned());
        }
    }

    /// The titles of the untrusted content the run read, each once, with what kind it is.
    /// Whether the run has been given any file's content.
    pub fn has_files(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn untrusted_sources(&self) -> Vec<String> {
        let mut seen = Vec::<String>::new();
        let mut out = Vec::new();
        for item in &self.items {
            if let Some(label) = &item.untrusted {
                if !seen.contains(&item.artifact_id) && out.len() < 5 {
                    seen.push(item.artifact_id.clone());
                    out.push(format!("{} ({label})", item.title));
                }
            }
        }
        out
    }

    /// The handle of a memory card the run is given, new the first time and the same afterwards.
    pub fn card_handle_for(&mut self, card: &repomemo_domain::MemoryCardSummary) -> String {
        if let Some((handle, _)) = self.cards.iter().find(|(_, known)| known.id == card.id) {
            return handle.clone();
        }
        let handle = format!("M{}", self.cards.len() + 1);
        self.cards.push((handle.clone(), card.clone()));
        handle
    }

    /// The card a handle (`M1`, `[m1]`) stands for.
    pub fn card(&self, handle: &str) -> Option<&repomemo_domain::MemoryCardSummary> {
        let wanted = handle.trim().trim_matches(['[', ']']).to_ascii_uppercase();
        self.cards
            .iter()
            .find(|(known, _)| *known == wanted)
            .map(|(_, card)| card)
    }

    /// Whether the run was given any memory card.
    pub fn has_cards(&self) -> bool {
        !self.cards.is_empty()
    }

    /// Records the lines of the passage a handle stands for.
    /// Where the passage behind a handle is in its file.
    pub fn set_locator(&mut self, handle: &str, locator: Option<String>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.handle == handle) {
            item.locator = locator;
        }
    }

    pub fn set_lines(&mut self, handle: &str, start_line: Option<i64>, end_line: Option<i64>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.handle == handle) {
            item.start_line = start_line;
            item.end_line = end_line;
        }
    }
}

/// What a read atom returns: the compact text the model reads, and the evidence it names.
pub(in crate::agent) struct ToolOutput {
    pub for_model: String,
    /// The handles this result used, in order, new or not.
    pub handles: Vec<String>,
}

impl ToolOutput {
    pub(in crate::agent) fn text(for_model: impl Into<String>) -> Self {
        Self {
            for_model: for_model.into(),
            handles: Vec::new(),
        }
    }
}

/// Lines joined and cut at a bound: lines that do not fit are left out and counted ("… 7 more").
pub(in crate::agent) fn bounded(lines: &[String], limit: usize) -> String {
    let mut out = String::new();
    let mut shown = 0;
    for line in lines {
        let extra = line.chars().count() + 1;
        if out.chars().count() + extra > limit {
            break;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
        shown += 1;
    }
    if shown < lines.len() {
        if shown == 0 {
            // A single line over the bound is cut, not dropped.
            out = shorten(&lines[0], limit.saturating_sub(1));
            shown = 1;
        }
        if shown < lines.len() {
            out.push_str(&format!("\n… {} more", lines.len() - shown));
        }
    }
    out
}

/// What `query_files` was asked for, read from the model's arguments.
struct FileQuery {
    text: String,
    kinds: Vec<repomemo_storage::KindFilter>,
    kind_words: Vec<String>,
    folder: Option<String>,
    language: Option<String>,
    modified_after: Option<String>,
    modified_before: Option<String>,
    min_bytes: Option<i64>,
    sort: Option<repomemo_storage::ArtifactSort>,
    descending: bool,
    limit: usize,
    group_by: Option<FileGrouping>,
}

/// What `query_files` groups the matching files by (V0.9.138).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileGrouping {
    Kind,
    Folder,
}

/// The most groups one result lists.
const GROUPS_MAX: usize = 20;

impl FileQuery {
    /// The request in words, for a message that nothing matched.
    fn describe(&self) -> String {
        let mut parts = Vec::new();
        if !self.text.is_empty() {
            parts.push(format!("“{}” in the name or path", self.text));
        }
        if !self.kind_words.is_empty() {
            parts.push(format!("of kind {}", self.kind_words.join(" or ")));
        }
        if let Some(folder) = &self.folder {
            parts.push(format!("in the folder {folder}"));
        }
        if let Some(language) = &self.language {
            parts.push(format!("in {language}"));
        }
        if let Some(after) = &self.modified_after {
            parts.push(format!("modified since {after}"));
        }
        if let Some(before) = &self.modified_before {
            parts.push(format!("modified before {before}"));
        }
        if let Some(bytes) = self.min_bytes {
            parts.push(format!("of at least {}", human_size(bytes)));
        }
        if parts.is_empty() {
            "that request".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

/// A date (`2026-03-01`) or a time (RFC 3339), as the index compares them.
fn date_argument(arguments: &Value, key: &str) -> std::result::Result<Option<String>, String> {
    let text = arg_text(arguments, key);
    if text.is_empty() {
        return Ok(None);
    }
    let valid = chrono::NaiveDate::parse_from_str(&text, "%Y-%m-%d").is_ok()
        || chrono::DateTime::parse_from_rfc3339(&text).is_ok();
    if valid {
        Ok(Some(text))
    } else {
        Err(format!("{key} must be a date such as 2026-03-01, not “{text}”."))
    }
}

/// A size in bytes, or with a unit: `1048576`, `500 KB`, `2 MB`, `1.5 GB`.
fn size_argument(arguments: &Value, key: &str) -> std::result::Result<Option<i64>, String> {
    let text = match arguments.get(key) {
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::String(text)) => text.trim().to_owned(),
        _ => return Ok(None),
    };
    if text.is_empty() {
        return Ok(None);
    }
    let lower = text.to_ascii_lowercase().replace(' ', "");
    let split = lower
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(lower.len());
    let (number, unit) = lower.split_at(split);
    let factor = match unit {
        "" | "b" => 1.0,
        "k" | "kb" => 1024.0,
        "m" | "mb" => 1024.0 * 1024.0,
        "g" | "gb" => 1024.0 * 1024.0 * 1024.0,
        _ => {
            return Err(format!(
                "{key} must be a number of bytes, or a size such as 500 KB, not “{text}”."
            ))
        }
    };
    match number.parse::<f64>() {
        Ok(value) if value >= 0.0 => Ok(Some((value * factor) as i64)),
        _ => Err(format!(
            "{key} must be a number of bytes, or a size such as 500 KB, not “{text}”."
        )),
    }
}

fn file_query_from(arguments: &Value) -> std::result::Result<FileQuery, String> {
    let mut kinds = Vec::new();
    let kind_words = arg_list(arguments, "kinds");
    for word in &kind_words {
        let extensions = match extensions_for_kind(word) {
            Some(extensions) => extensions.iter().map(|extension| (*extension).to_owned()).collect(),
            // Not a word for a kind: it may be an extension itself ("rs", ".toml").
            None => vec![word.trim().to_owned()],
        };
        kinds.push(repomemo_storage::KindFilter {
            extensions,
            ..Default::default()
        });
    }
    let sort = match arg_text(arguments, "sort").as_str() {
        "" => None,
        word => Some(
            repomemo_storage::ArtifactSort::parse(word)
                .ok_or_else(|| format!("sort must be size, modified, created or name, not “{word}”."))?,
        ),
    };
    // Largest, latest and newest first unless the model says otherwise; names run from A.
    let descending = arguments
        .get("descending")
        .and_then(Value::as_bool)
        .unwrap_or(sort != Some(repomemo_storage::ArtifactSort::Title));
    let language = Some(arg_text(arguments, "language")).filter(|language| !language.is_empty());
    let folder = Some(arg_text(arguments, "folder")).filter(|folder| !folder.is_empty());
    let group_by = match arg_text(arguments, "group_by").to_ascii_lowercase().as_str() {
        "" | "none" => None,
        "kind" | "type" => Some(FileGrouping::Kind),
        "folder" | "top_folder" | "directory" => Some(FileGrouping::Folder),
        other => return Err(format!("group_by must be kind or folder, not “{other}”.")),
    };
    Ok(FileQuery {
        group_by,
        text: arg_text(arguments, "text"),
        kinds,
        kind_words,
        folder,
        language,
        modified_after: date_argument(arguments, "modified_after")?,
        modified_before: date_argument(arguments, "modified_before")?,
        min_bytes: size_argument(arguments, "min_bytes")?,
        sort,
        descending,
        limit: arguments
            .get("limit")
            .and_then(|value| {
                value
                    .as_u64()
                    .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
            })
            .map_or(20, |value| value as usize),
    })
}

/// A size as people read it: `812 B`, `4.2 KB`, `1.3 GB`.
pub(in crate::agent) fn human_size(bytes: i64) -> String {
    let bytes = bytes.max(0) as f64;
    if bytes < 1024.0 {
        return format!("{} B", bytes as i64);
    }
    let mut value = bytes / 1024.0;
    let mut unit = "KB";
    for next in ["MB", "GB"] {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    format!("{value:.1} {unit}")
}

/// The kind a file counts under when files are grouped by kind: the name of the kind it belongs to ("PDFs", "Word documents"), else
/// its extension, else `other`.
fn kind_group(path: &str) -> String {
    let extension = format!(".{}", kind_label(path));
    match crate::agent::filters::KINDS
        .iter()
        .find(|kind| kind.extensions.contains(&extension.as_str()))
    {
        Some(kind) => kind.plural.to_owned(),
        None if extension == ".file" => "other".to_owned(),
        None => extension.trim_start_matches('.').to_owned(),
    }
}

fn state_note(state: Option<&str>) -> String {
    match state {
        Some(state) if state != "active" => format!(" · {}", state.replace('_', " ")),
        _ => String::new(),
    }
}

impl RepoMemoCore {
    /// The lifecycle state of each file of a workspace that has one; a file with none is `active`.
    async fn lifecycle_by_file(&self, workspace_id: &str) -> std::collections::HashMap<String, String> {
        self.storage
            .workspace_lifecycle_states(workspace_id)
            .await
            .map(|states| states.into_iter().map(|(id, (status, _))| (id, status)).collect())
            .unwrap_or_default()
    }

    /// What a search is narrowed to besides its words (V0.14.15), or what to tell the model about a filter that means nothing here. With a
    /// decision status, the days are those the decisions were made on.
    async fn search_filters(
        &self,
        workspace_id: &str,
        arguments: &Value,
    ) -> Result<std::result::Result<SearchRequest, String>> {
        let mut chosen = SearchRequest::default();
        match (date_argument(arguments, "after"), date_argument(arguments, "before")) {
            (Ok(after), Ok(before)) => {
                let day = |date: String| date.chars().take(10).collect::<String>();
                (chosen.modified_after, chosen.modified_before) = (after.map(day), before.map(day));
            }
            (Err(problem), _) | (_, Err(problem)) => return Ok(Err(problem)),
        }
        let state = arg_text(arguments, "state").to_lowercase().replace(' ', "_");
        if !state.is_empty() {
            const STATES: [&str; 5] = ["active", "needs_review", "verified", "outdated", "superseded"];
            if !STATES.contains(&state.as_str()) {
                return Ok(Err(format!(
                    "state must be one of {}, not “{state}”.",
                    STATES.join(", ")
                )));
            }
            chosen.lifecycle_statuses = vec![state];
        }
        let (source, language) = (arg_text(arguments, "source"), arg_text(arguments, "language"));
        if !source.is_empty() || !language.is_empty() {
            let files = self.cairn_artifacts(workspace_id).await?;
            let mut sources = std::collections::BTreeSet::new();
            let mut languages = std::collections::BTreeSet::new();
            for file in &files {
                sources.insert(file.source_name.as_str());
                languages.extend(file.language.as_deref());
            }
            if !source.is_empty() {
                let wanted = source.to_lowercase();
                let named = files
                    .iter()
                    .filter(|file| file.source_name.to_lowercase().contains(&wanted));
                let ids: std::collections::BTreeSet<&String> = named.map(|file| &file.source_id).collect();
                if ids.is_empty() {
                    let known = sources.into_iter().take(20).collect::<Vec<_>>().join(", ");
                    return Ok(Err(format!(
                        "No source is named like “{source}”. The sources are: {known}."
                    )));
                }
                chosen.source_ids = ids.into_iter().cloned().collect();
            }
            if !language.is_empty() {
                let known = languages.iter().filter(|known| known.eq_ignore_ascii_case(&language));
                chosen.languages = known.map(|known| (*known).to_owned()).collect();
                if chosen.languages.is_empty() {
                    let known = languages.into_iter().take(40).collect::<Vec<_>>().join(", ");
                    return Ok(Err(format!("No file is in “{language}”. The languages are: {known}.")));
                }
            }
        }
        let decision = arg_text(arguments, "decision").to_lowercase();
        if !decision.is_empty() {
            let (after, before) = (chosen.modified_after.take(), chosen.modified_before.take());
            let in_time = |day: Option<&str>| {
                after.as_deref().is_none_or(|after| day.is_some_and(|day| day >= after))
                    && before
                        .as_deref()
                        .is_none_or(|before| day.is_some_and(|day| day <= before))
            };
            let decisions = self.decisions(workspace_id, crate::EdgeReader::Agent).await?;
            let fitting = decisions
                .into_iter()
                .filter(|entry| entry.status == decision && in_time(entry.decided_on.as_deref()));
            chosen.artifact_ids = fitting.map(|entry| entry.artifact_id).collect();
            if chosen.artifact_ids.is_empty() {
                return Ok(Err(format!(
                    "No decision is {decision} in that time. A decision is proposed, accepted, rejected or superseded; list_decisions shows them all."
                )));
            }
            // A replaced decision is retired, and was asked for by name.
            if decision == "superseded" && chosen.lifecycle_statuses.is_empty() {
                chosen.lifecycle_statuses = ["active", "needs_review", "verified", "outdated", "superseded"]
                    .map(str::to_owned)
                    .to_vec();
            }
        }
        Ok(Ok(chosen))
    }

    /// Passages that match a query, by keywords and by meaning where the workspace has embeddings, with a handle each.
    pub(in crate::agent) async fn tool_search_evidence(
        &self,
        ledger: &mut EvidenceLedger,
        arguments: &Value,
    ) -> Result<ToolOutput> {
        let query = &arg_text(arguments, "query");
        let folder = arg_text(arguments, "folder");
        let limit = arg_number(arguments, "limit", EVIDENCE_SEARCH_MAX);
        if query.is_empty() {
            return Ok(ToolOutput::text("Give some words to search for."));
        }
        let workspace_id = ledger.workspace_id().to_owned();
        let folder_id = match folder.as_str() {
            "" => None,
            wanted => {
                let folders = self.storage.list_folders(&workspace_id).await?;
                match choose_folder(wanted, &folders) {
                    FolderChoice::One(found) => Some(found.id),
                    FolderChoice::TopLevel => None,
                    FolderChoice::Many(names) => {
                        return Ok(ToolOutput::text(format!(
                            "Several folders match \"{wanted}\": {}. Name one by its full path.",
                            names.join(", ")
                        )))
                    }
                    FolderChoice::Missing(_) => {
                        return Ok(ToolOutput::text(format!("There is no folder named \"{wanted}\".")))
                    }
                }
            }
        };
        let filter = parse_filter(&arg_list(arguments, "kinds").join(" "));
        let chosen = match self.search_filters(&workspace_id, arguments).await? {
            Ok(chosen) => chosen,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let (passages, chars) = search_room(ledger.window_tokens);
        let limit = limit.clamp(1, passages);
        let mut found = self
            .search_workspace_broadening(SearchRequest {
                workspace_id: workspace_id.clone(),
                query: query.to_owned(),
                // Ask for more than is shown when a kind filter will drop some.
                limit: Some(if filter.kinds.is_empty() { limit } else { limit * 3 } as i64),
                folder_id,
                ..chosen
            })
            .await?;
        // What a workspace administrator closed to CAIRN is never found (V0.9.93).
        self.drop_closed_hits(&workspace_id, &mut found).await;
        if !filter.kinds.is_empty() {
            found.retain(|hit| {
                let path = hit.path.to_lowercase();
                filter.kinds.iter().any(|&index| {
                    filters::KINDS[index]
                        .extensions
                        .iter()
                        .any(|extension| path.ends_with(extension))
                })
            });
        }
        found.truncate(limit);
        if found.is_empty() {
            return Ok(ToolOutput::text(format!(
                "No indexed passage matched \"{query}\"{}. {LOOK_AGAIN}{}",
                match SEARCH_FILTERS.iter().any(|name| !arg_text(arguments, name).is_empty()) {
                    true => " with these filters; try fewer",
                    false => "",
                },
                self.unseen_note(&workspace_id, query).await
            )));
        }
        let states = self.lifecycle_by_file(&workspace_id).await;
        // The best ones whole (V0.11.277): a passage found by meaning is often not in its first 600 characters.
        let best: Vec<String> = found
            .iter()
            .take(NEIGHBOUR_PASSAGES)
            .map(|hit| hit.chunk_id.clone())
            .collect();
        let whole = self.storage.chunk_texts(&best).await.unwrap_or_default();
        let changed = self.changed_dates(&found).await;
        let mut handles = Vec::new();
        let decisions = self
            .storage
            .decision_statuses(ledger.workspace_id())
            .await
            .unwrap_or_default();
        let mut lines = Vec::new();
        for (position, hit) in found.iter().enumerate() {
            let state = states.get(&hit.artifact_id).map(String::as_str);
            let around = if position < NEIGHBOUR_PASSAGES {
                self.neighbour_context(&hit.artifact_id, &hit.chunk_id).await
            } else {
                String::new()
            };
            let handle = ledger.handle_for(
                EvidenceKind::Passage,
                &hit.artifact_id,
                Some(&hit.chunk_id),
                &hit.title,
                &hit.path,
                state.or(Some("active")),
            );
            ledger.set_lines(&handle, hit.start_line, hit.end_line);
            ledger.set_locator(&handle, hit.locator.clone());
            let source = untrusted_label(&hit.artifact_type, &hit.path);
            if let Some(label) = source {
                ledger.mark_untrusted(&handle, label);
            }
            let origin = Origin {
                decision: decisions.get(&hit.artifact_id).map(String::as_str),
                title: &hit.title,
                path: &hit.path,
                artifact_type: &hit.artifact_type,
                start_line: hit.start_line,
                end_line: hit.end_line,
                state,
                changed: changed.get(&hit.artifact_id).map(String::as_str),
            };
            let text = match whole.get(&hit.chunk_id).filter(|_| position < NEIGHBOUR_PASSAGES) {
                Some(text) => whole_passage(text),
                None => shorten(
                    &hit.snippet.split_whitespace().collect::<Vec<_>>().join(" "),
                    PASSAGE_CHARS,
                ),
            };
            let text = format!("{text}{around}");
            let text = match source {
                Some(label) => quote_untrusted(label, &text),
                None => text,
            };
            // The line is the server's; the file's own words come after it.
            let copies: Vec<&str> = hit.copies.iter().map(|copy| copy.title.as_str()).collect();
            let copies = match copies.is_empty() {
                true => String::new(),
                false => format!(" · the same text is in {}", copies.join(", ")),
            };
            lines.push(format!("[{handle}] {}{copies}: {text}", origin.line()));
            handles.push(handle);
        }
        let mut for_model = bounded(&lines, chars);
        if found.len() < LITTLE_FOUND.min(limit) {
            for_model.push_str(&format!("\n({LOOK_AGAIN})"));
        }
        for_model.push_str(&self.partly_read_note(ledger, &handles).await);
        for_model.push_str(&self.unseen_note(&workspace_id, query).await);
        Ok(ToolOutput { for_model, handles })
    }

    /// The end of the passage before a matched one and the start of the passage after it, when they sit under the same
    /// heading, so a sentence whose subject is next door keeps its meaning. Empty when there is nothing to add. The
    /// matched passage is still the one cited.
    async fn neighbour_context(&self, artifact_id: &str, chunk_id: &str) -> String {
        let Ok(chunks) = self.storage.list_chunks_for_artifact(artifact_id).await else {
            return String::new();
        };
        let Some(at) = chunks.iter().position(|chunk| chunk.id == chunk_id) else {
            return String::new();
        };
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = String::new();
        if let Some(before) = at.checked_sub(1).and_then(|index| chunks.get(index)) {
            if before.heading_path == chunks[at].heading_path {
                let text = flat(&before.text);
                let skip = text.chars().count().saturating_sub(NEIGHBOUR_CHARS);
                let tail: String = text.chars().skip(skip).collect();
                if !tail.is_empty() {
                    out.push_str(&format!(" [just before: …{tail}]"));
                }
            }
        }
        if let Some(after) = chunks.get(at + 1) {
            if after.heading_path == chunks[at].heading_path {
                let head = shorten(&flat(&after.text), NEIGHBOUR_CHARS);
                if !head.is_empty() {
                    out.push_str(&format!(" [just after: {head}]"));
                }
            }
        }
        out
    }

    /// The file a name, a path or an id means in this workspace: the one file, or what to say instead.
    pub(in crate::agent) async fn tool_file(
        &self,
        ledger: &mut EvidenceLedger,
        file: &str,
    ) -> Result<std::result::Result<ArtifactSummary, String>> {
        let file = file.trim();
        if file.is_empty() {
            return Ok(Err("Name the file.".to_owned()));
        }
        // A handle the model was given stands for a file of this run.
        if let Some(item) = ledger.get(file) {
            if let Ok(summary) = self.storage.get_artifact_summary(&item.artifact_id).await {
                if summary.workspace_id == ledger.workspace_id() {
                    if self
                        .storage
                        .closed_artifact_ids(ledger.workspace_id())
                        .await?
                        .contains(&summary.id)
                    {
                        return Ok(Err(format!("No file in this workspace is named like \"{file}\".")));
                    }
                    return Ok(Ok(summary));
                }
            }
        }
        let matches = self.match_files(ledger.workspace_id(), file).await?;
        match matches.as_slice() {
            [] => Ok(Err(self.miss_for_model(ledger, file).await?)),
            [only] => Ok(Ok(only.artifact.clone())),
            [first, rest @ ..] if first.exact && !rest.iter().any(|other| other.exact) => {
                Ok(Ok(first.artifact.clone()))
            }
            many => Ok(Err(format!(
                "Several files match \"{file}\": {}. Name one by its path.",
                many.iter()
                    .take(FILE_CHOICE_LIMIT)
                    .map(|found| found.artifact.path.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        }
    }

    /// A file's text a few chunks at a time, each chunk with a handle, and where the next page starts: at a chunk, or inside one that is
    /// longer than a page.
    pub(in crate::agent) async fn tool_read_file(
        &self,
        ledger: &mut EvidenceLedger,
        arguments: &Value,
    ) -> Result<ToolOutput> {
        let file = &arg_text(arguments, "file");
        let from_chunk = arg_number(arguments, "from_chunk", 0);
        let mut from_char = arg_number(arguments, "from_char", 0);
        let named = arg_text(arguments, "part");
        let chunks = arg_number(
            arguments,
            "chunks",
            if named.is_empty() { 3 } else { READ_FILE_CHUNKS_MAX },
        );
        let summary = match self.tool_file(ledger, file).await? {
            Ok(summary) => summary,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let detail = match self.storage.get_artifact(&summary.id).await {
            Ok(detail) if detail.summary.workspace_id == ledger.workspace_id() => detail,
            _ => return Ok(ToolOutput::text(self.miss_for_model(ledger, file).await?)),
        };
        let mut all = detail.chunks;
        all.sort_by_key(|chunk| chunk.chunk_index);
        if all.is_empty() {
            return Ok(ToolOutput::text(format!(
                "{} has no text to read: {}",
                summary.path,
                self.why_no_text(&summary).await
            )));
        }
        if named.eq_ignore_ascii_case("outline") {
            let (mut sections, rest) = outline(&all, from_chunk, TOOL_OUTPUT_CHARS - 400);
            sections.insert(
                0,
                format!("{} ({}) — outline of {} chunks", summary.title, summary.path, all.len()),
            );
            if let Some(at) = rest {
                sections.push(format!(
                    "(More: call read_file again with the same part and from_chunk={at}.)"
                ));
            }
            let text = sections.join("\n");
            return Ok(ToolOutput::text(
                match untrusted_label(&summary.artifact_type, &summary.path) {
                    Some(label) => quote_untrusted(label, &text),
                    None => text,
                },
            ));
        }
        // A named place is read as if it were the whole file.
        if !named.is_empty() {
            let Some(part) = parse_part(&named) else {
                return Ok(ToolOutput::text(format!(
                    "\"{named}\" is not a part of a file: write {PART_FORMS}."
                )));
            };
            let around = match &part {
                Part::Around(handle) => ledger.get(handle).and_then(|item| item.chunk_id.clone()),
                _ => None,
            };
            all = match choose_part(&part, all, around.as_deref()) {
                Ok(found) => found,
                Err(problem) => return Ok(ToolOutput::text(format!("{} {problem}.", summary.path))),
            };
        }
        let total = all.len();
        let chunks = chunks.clamp(1, READ_FILE_CHUNKS_MAX);
        if from_chunk >= total {
            return Ok(ToolOutput::text(format!(
                "{} has {total} chunks; from_chunk {from_chunk} is past the end.",
                summary.path
            )));
        }
        let state = self.lifecycle_by_file(ledger.workspace_id()).await;
        let state = state.get(&summary.id).map(String::as_str).or(Some("active"));
        let source = untrusted_label(&summary.artifact_type, &summary.path);
        // Room for the first and the last line of the page.
        let mut room = TOOL_OUTPUT_CHARS - 400;
        let mut lines = Vec::new();
        let mut handles = Vec::new();
        // Where a passage longer than the page was left.
        let mut inside = None;
        for chunk in all.iter().skip(from_chunk).take(chunks) {
            let heading = chunk.place().map(|heading| format!(" {heading}:")).unwrap_or_default();
            let whole = without_blank_ends(&chunk.text);
            let rest: String = whole.chars().skip(from_char).collect();
            // Only a passage that is alone on its page is cut, at the end of a line when there is one.
            let shown = if lines.is_empty() && rest.chars().count() > room {
                let cut: String = rest.chars().take(room).collect();
                let line_end = cut.rfind('\n').filter(|at| *at > cut.len() / 2);
                line_end.map_or(cut.clone(), |at| cut[..=at].to_owned())
            } else {
                rest.clone()
            };
            let text = match source {
                Some(label) => quote_untrusted(label, &shown),
                None => shown.clone(),
            };
            // The page ends at the last passage that fits; the next one starts there.
            let size = heading.chars().count() + text.chars().count() + 10;
            if size > room && !lines.is_empty() {
                break;
            }
            room = room.saturating_sub(size);
            let handle = ledger.handle_for(
                EvidenceKind::Passage,
                &summary.id,
                Some(&chunk.id),
                &summary.title,
                &summary.path,
                state,
            );
            ledger.set_lines(&handle, chunk.start_line, chunk.end_line);
            ledger.set_locator(&handle, chunk.place());
            if let Some(label) = source {
                ledger.mark_untrusted(&handle, label);
            }
            lines.push(format!("[{handle}]{heading}\n{text}"));
            handles.push(handle);
            if shown.len() < rest.len() {
                inside = Some(from_char + shown.chars().count());
                break;
            }
            from_char = 0;
        }
        let shown_to = from_chunk + lines.len() - 1;
        let (place, same) = match named.is_empty() {
            true => (String::new(), ""),
            false => (format!("{named}: "), "the same part and "),
        };
        lines.insert(
            0,
            format!(
                "{} ({}){} — {place}chunks {from_chunk}-{} of {total}",
                summary.title,
                summary.path,
                state_note(state),
                shown_to
            ),
        );
        if let Some(at) = inside {
            lines.push(format!(
                "(More: this chunk goes on; call read_file again with {same}from_chunk={shown_to} and from_char={at}.)"
            ));
        } else if shown_to + 1 < total {
            lines.push(format!(
                "(More: call read_file again with {same}from_chunk={}.)",
                shown_to + 1
            ));
        }
        let mut for_model = lines.join("\n");
        for_model.push_str(&self.partly_read_note(ledger, &handles).await);
        Ok(ToolOutput { for_model, handles })
    }

    /// What the model is told when no file is named like what it asked for (V0.9.140): the closest files with handles it can read at
    /// once, and the tools to try next. A workspace with no files says so.
    async fn miss_for_model(&self, ledger: &mut EvidenceLedger, file: &str) -> Result<String> {
        let workspace_id = ledger.workspace_id().to_owned();
        let closest = self.closest_files(&workspace_id, file, CLOSEST_SHOWN).await?;
        if closest.is_empty() && self.cairn_artifacts(&workspace_id).await?.is_empty() {
            return Ok("This workspace has no files yet.".to_owned());
        }
        let mut text = format!("No file in this workspace is named like \"{file}\".");
        if closest.is_empty() {
            text.push_str(
                " Use query_files to filter files by kind, size or date, or search_evidence to search inside files.",
            );
            return Ok(text);
        }
        let states = self.lifecycle_by_file(&workspace_id).await;
        let mut listed = Vec::new();
        for found in &closest {
            let state = states.get(&found.id).map(String::as_str).or(Some("active"));
            let handle = ledger.handle_for(EvidenceKind::File, &found.id, None, &found.title, &found.path, state);
            listed.push(format!("[{handle}] {}", found.path));
        }
        text.push_str(&format!(
            " The closest files are: {}. Use read_file with one of those handles, query_files to filter files by kind, size or date, or search_evidence to search inside files.",
            listed.join("; ")
        ));
        Ok(text)
    }

    /// The files a filter means ("the pdfs in Finance"), by path, each with a handle and its state.
    pub(in crate::agent) async fn tool_list_files(
        &self,
        ledger: &mut EvidenceLedger,
        filter: &str,
        limit: usize,
    ) -> Result<ToolOutput> {
        let workspace_id = ledger.workspace_id().to_owned();
        let parsed = parse_filter(filter);
        let files = match self.filter_files(&workspace_id, &parsed).await? {
            Ok(files) => files,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        if files.is_empty() {
            return Ok(ToolOutput::text(format!(
                "There are no {} in this workspace.",
                parsed.describe()
            )));
        }
        let limit = limit.clamp(1, LIST_FILES_MAX);
        let states = self.lifecycle_by_file(&workspace_id).await;
        let total = files.len();
        let mut handles = Vec::new();
        let mut lines = vec![format!("{total} {}:", parsed.describe())];
        for file in files.iter().take(limit) {
            let state = states.get(&file.id).map(String::as_str).or(Some("active"));
            let handle = ledger.handle_for(EvidenceKind::File, &file.id, None, &file.title, &file.path, state);
            if let Some(label) = untrusted_label(&file.artifact_type, &file.path) {
                ledger.mark_untrusted(&handle, label);
            }
            lines.push(format!("[{handle}] {}{}", file.path, state_note(state)));
            handles.push(handle);
        }
        if total > limit {
            lines.push(format!("… {} more; narrow the filter to see them.", total - limit));
        }
        Ok(ToolOutput {
            for_model: bounded(&lines, TOOL_OUTPUT_CHARS),
            handles,
        })
    }

    /// The matching files counted by kind or by top folder, largest group first (V0.9.138). The filters have already been applied.
    async fn grouped_files(
        &self,
        workspace_id: &str,
        files: &[ArtifactSummary],
        grouping: FileGrouping,
        total_bytes: i64,
    ) -> Result<ToolOutput> {
        let mut groups: std::collections::BTreeMap<String, (usize, i64)> = std::collections::BTreeMap::new();
        let mut add = |name: String, bytes: i64| {
            let entry = groups.entry(name).or_default();
            entry.0 += 1;
            entry.1 += bytes.max(0);
        };
        match grouping {
            FileGrouping::Kind => {
                for file in files {
                    add(kind_group(&file.path), file.size_bytes);
                }
            }
            FileGrouping::Folder => {
                // A file belongs to the top folder that holds it, however deep; a file in no folder is counted apart.
                let mut owner = std::collections::HashMap::<String, String>::new();
                for folder in self
                    .storage
                    .list_folders(workspace_id)
                    .await?
                    .into_iter()
                    .filter(|folder| folder.parent_id.is_none())
                {
                    let (_, ids) = self.storage.folder_subtree(&folder.id).await?;
                    for id in ids {
                        owner.insert(id, folder.name.clone());
                    }
                }
                for file in files {
                    add(
                        owner.get(&file.id).cloned().unwrap_or_else(|| "(no folder)".to_owned()),
                        file.size_bytes,
                    );
                }
            }
        }
        let mut ordered = groups.into_iter().collect::<Vec<_>>();
        ordered.sort_by(|a, b| {
            b.1 .1
                .cmp(&a.1 .1)
                .then(b.1 .0.cmp(&a.1 .0))
                .then_with(|| a.0.cmp(&b.0))
        });
        let count = ordered.len();
        let mut lines = ordered
            .iter()
            .take(GROUPS_MAX)
            .map(|(name, (files, bytes))| {
                format!(
                    "{name}: {files} {} · {}",
                    plural(*files, "file", "files"),
                    human_size(*bytes)
                )
            })
            .collect::<Vec<_>>();
        lines.push(format!(
            "{count} {} over {} {} ({} in total){}",
            plural(count, "group", "groups"),
            files.len(),
            plural(files.len(), "file", "files"),
            human_size(total_bytes),
            if count > GROUPS_MAX {
                format!("; the largest {GROUPS_MAX} are shown")
            } else {
                String::new()
            }
        ));
        Ok(ToolOutput::text(bounded(&lines, TOOL_OUTPUT_CHARS)))
    }

    /// Files by their properties (V0.9.137): the ones that match, in the order asked for, each with its size and the day it was
    /// changed, and how many match and how large they are together. It reads the index, never the disk, and leaves out what CAIRN
    /// may not read: closed folders and a quarantined connector's files.
    pub(in crate::agent) async fn tool_query_files(
        &self,
        ledger: &mut EvidenceLedger,
        arguments: &Value,
    ) -> Result<ToolOutput> {
        let workspace_id = ledger.workspace_id().to_owned();
        let query = match file_query_from(arguments) {
            Ok(query) => query,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let folder_ids = match query.folder.as_deref() {
            None => None,
            Some(wanted) => match self.folder_file_ids(&workspace_id, wanted).await? {
                Ok(ids) => Some(ids),
                Err(problem) => return Ok(ToolOutput::text(problem)),
            },
        };
        let (mut files, _) = self
            .storage
            .query_artifacts(&repomemo_storage::ArtifactQuery {
                workspace_id: workspace_id.clone(),
                text: query.text.clone(),
                languages: query.language.iter().cloned().collect(),
                kinds: query.kinds.clone(),
                sort: query.sort,
                descending: query.descending,
                modified_after: query.modified_after.clone(),
                modified_before: query.modified_before.clone(),
                min_bytes: query.min_bytes,
                hide_quarantined: true,
                ..Default::default()
            })
            .await?;
        let closed = self.storage.closed_artifact_ids(&workspace_id).await?;
        files.retain(|file| !closed.contains(&file.id) && folder_ids.as_ref().is_none_or(|ids| ids.contains(&file.id)));
        if files.is_empty() {
            return Ok(ToolOutput::text(format!("No files match {}.", query.describe())));
        }
        let total = files.len();
        let total_bytes = files.iter().map(|file| file.size_bytes.max(0)).sum::<i64>();
        if let Some(grouping) = query.group_by {
            return self.grouped_files(&workspace_id, &files, grouping, total_bytes).await;
        }
        let limit = query.limit.clamp(1, LIST_FILES_MAX);
        let states = self.lifecycle_by_file(&workspace_id).await;
        let mut handles = Vec::new();
        let mut lines = Vec::new();
        for file in files.iter().take(limit) {
            let state = states.get(&file.id).map(String::as_str).or(Some("active"));
            let handle = ledger.handle_for(EvidenceKind::File, &file.id, None, &file.title, &file.path, state);
            if let Some(label) = untrusted_label(&file.artifact_type, &file.path) {
                ledger.mark_untrusted(&handle, label);
            }
            lines.push(format!(
                "[{handle}] {} · {} · {} · modified {}{}",
                file.path,
                kind_label(&file.path),
                human_size(file.size_bytes),
                file.updated_at.get(..10).unwrap_or(&file.updated_at),
                state_note(state)
            ));
            handles.push(handle);
        }
        lines.push(format!(
            "Showing {} of {total} {} ({} in total)",
            handles.len(),
            plural(total, "file", "files"),
            human_size(total_bytes)
        ));
        Ok(ToolOutput {
            for_model: bounded(&lines, TOOL_OUTPUT_CHARS),
            handles,
        })
    }

    /// The workspace's decisions (V0.11.300), the accepted ones first, each with who decided, when, what it replaced and what replaced it.
    pub(in crate::agent) async fn tool_list_decisions(
        &self,
        ledger: &mut EvidenceLedger,
        status: &str,
        text: &str,
    ) -> Result<ToolOutput> {
        let status = status.trim().to_ascii_lowercase();
        let words = text.trim().to_lowercase();
        let mut found = self
            .decisions(ledger.workspace_id(), crate::EdgeReader::Agent)
            .await?
            .into_iter()
            .filter(|entry| status.is_empty() || entry.status == status)
            .filter(|entry| {
                words.is_empty()
                    || entry.title.to_lowercase().contains(&words)
                    || entry.path.to_lowercase().contains(&words)
            })
            .collect::<Vec<_>>();
        let rank = |status: &str| match status {
            "accepted" => 0,
            "proposed" => 1,
            "rejected" => 2,
            _ => 3,
        };
        found.sort_by_key(|entry| rank(&entry.status));
        if found.is_empty() {
            return Ok(ToolOutput::text("No decision matches."));
        }
        let mut lines = vec![format!(
            "{} {}:",
            found.len(),
            if found.len() == 1 { "decision" } else { "decisions" }
        )];
        for entry in found.iter().take(RELATED_MAX) {
            let state = (entry.status == "superseded").then_some("superseded");
            let handle = ledger.handle_for(
                EvidenceKind::File,
                &entry.artifact_id,
                None,
                &entry.title,
                &entry.path,
                state,
            );
            let mut line = format!("[{handle}] {} ({}) · {}", entry.title, entry.path, entry.status);
            if let Some(day) = &entry.decided_on {
                line.push_str(&format!(" · decided {day}"));
            }
            if !entry.deciders.is_empty() {
                line.push_str(&format!(" · by {}", entry.deciders.join(", ")));
            }
            if let Some(newer) = &entry.superseded_by {
                line.push_str(&format!(" · replaced by {}", newer.title));
            }
            if !entry.replaces.is_empty() {
                let earlier = entry
                    .replaces
                    .iter()
                    .map(|earlier| earlier.title.as_str())
                    .collect::<Vec<_>>();
                line.push_str(&format!(" · replaces {}", earlier.join(", ")));
            }
            lines.push(line);
        }
        Ok(ToolOutput::text(lines.join("\n")))
    }

    /// What a file is connected to (V0.11.294): the memory cards that cite it, the documents that link to it, the files it
    /// replaces or that replace it, and the tasks and projects that refer to it. A closed folder's files never appear.
    pub(in crate::agent) async fn tool_related(&self, ledger: &mut EvidenceLedger, file: &str) -> Result<ToolOutput> {
        let summary = match self.tool_file(ledger, file).await? {
            Ok(summary) => summary,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let workspace_id = ledger.workspace_id().to_owned();
        let connections = self
            .connections(&workspace_id, "file", &summary.id, crate::EdgeReader::Agent)
            .await?;
        if connections.is_empty() {
            return Ok(ToolOutput::text(format!(
                "{} is not connected to anything yet.",
                summary.title
            )));
        }
        let mut lines = vec![format!("Connected to {}:", summary.title)];
        for connection in connections.iter().take(RELATED_MAX) {
            let how = connection_phrase(connection);
            if connection.kind == "file" {
                let Ok(other) = self.storage.get_artifact_summary(&connection.id).await else {
                    continue;
                };
                let handle = ledger.handle_for(EvidenceKind::File, &other.id, None, &other.title, &other.path, None);
                if let Some(label) = untrusted_label(&other.artifact_type, &other.path) {
                    ledger.mark_untrusted(&handle, label);
                }
                lines.push(format!("[{handle}] {} ({}) {how}", other.title, other.path));
            } else {
                let kind = match connection.kind.as_str() {
                    "card" => "memory card",
                    other => other,
                };
                lines.push(format!("{kind} “{}” {how}", connection.title));
            }
        }
        Ok(ToolOutput::text(lines.join("\n")))
    }

    /// Where a function, class or method is defined, by name (V0.11.294), for an outside agent.
    pub(in crate::agent) async fn tool_find_symbol(
        &self,
        ledger: &mut EvidenceLedger,
        name: &str,
    ) -> Result<ToolOutput> {
        let name = name.trim_matches(|c: char| c == '`' || c == '(' || c == ')' || c.is_whitespace());
        if name.is_empty() {
            return Ok(ToolOutput::text("Give the name of the function, class or method."));
        }
        let workspace_id = ledger.workspace_id().to_owned();
        let closed = self.storage.closed_artifact_ids(&workspace_id).await?;
        let found: Vec<_> = self
            .search_symbols(workspace_id, name.to_owned())
            .await?
            .into_iter()
            .filter(|hit| !closed.contains(&hit.symbol.artifact_id))
            .collect();
        if found.is_empty() {
            return Ok(ToolOutput::text(format!(
                "No indexed code defines a symbol named like “{name}”."
            )));
        }
        let mut lines = vec![format!("Definitions named like “{name}”:")];
        for hit in found.iter().take(RELATED_MAX) {
            let handle = ledger.handle_for(
                EvidenceKind::File,
                &hit.symbol.artifact_id,
                None,
                &hit.path,
                &hit.path,
                None,
            );
            let at = hit.symbol.start_line.map(|line| format!(":{line}")).unwrap_or_default();
            lines.push(format!(
                "[{handle}] `{}` ({:?}) in {}{at}",
                hit.symbol.name, hit.symbol.kind, hit.path
            ));
        }
        Ok(ToolOutput::text(lines.join("\n")))
    }

    /// The team's memory cards that answer a question (V0.11.294), the current ones first, for an outside agent; the
    /// newest cards when no words are given.
    pub(in crate::agent) async fn tool_recall_memory(
        &self,
        ledger: &mut EvidenceLedger,
        question: &str,
    ) -> Result<ToolOutput> {
        let workspace_id = ledger.workspace_id().to_owned();
        let words = crate::agent::team_memory::significant_words(question);
        let cards = if words.is_empty() {
            let mut newest = self.storage.list_memory_cards(&workspace_id).await?;
            newest.truncate(crate::agent::team_memory::TEAM_MEMORY_CARDS);
            newest
        } else {
            self.cards_for(&workspace_id, &words, question)
                .await
                .unwrap_or_default()
        };
        let terms = self
            .storage
            .list_glossary(&workspace_id, true)
            .await
            .unwrap_or_default();
        let defined = crate::glossary::matching_terms(&terms, question, &words)
            .into_iter()
            .take(10)
            .map(|term| {
                format!(
                    "- {}: {}",
                    term.term,
                    term.definition.split_whitespace().collect::<Vec<_>>().join(" ")
                )
            })
            .collect::<Vec<_>>();
        let glossary = if defined.is_empty() {
            String::new()
        } else {
            format!("\n\nGlossary:\n{}", defined.join("\n"))
        };
        if cards.is_empty() {
            return Ok(ToolOutput::text(if glossary.is_empty() {
                "There is no memory card about that.".to_owned()
            } else {
                format!("There is no memory card about that.{glossary}")
            }));
        }
        let with_handles = cards
            .into_iter()
            .take(crate::agent::team_memory::TEAM_MEMORY_CARDS)
            .map(|card| (ledger.card_handle_for(&card), card))
            .collect::<Vec<_>>();
        let block = crate::agent::team_memory::team_memory_block(&with_handles, &workspace_id);
        Ok(ToolOutput::text(format!("{block}{glossary}")))
    }

    /// What is known about a file apart from its text: its state, who owns and reviews it, its versions, where it came from
    /// and what names it.
    pub(in crate::agent) async fn tool_file_facts(
        &self,
        ledger: &mut EvidenceLedger,
        file: &str,
    ) -> Result<ToolOutput> {
        let summary = match self.tool_file(ledger, file).await? {
            Ok(summary) => summary,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let lifecycle = self.storage.get_artifact_lifecycle(&summary.id).await.ok();
        let state = lifecycle
            .as_ref()
            .map(|found| found.status.as_str())
            .unwrap_or("active");
        let handle = ledger.handle_for(
            EvidenceKind::File,
            &summary.id,
            None,
            &summary.title,
            &summary.path,
            Some(state),
        );
        if let Some(label) = untrusted_label(&summary.artifact_type, &summary.path) {
            ledger.mark_untrusted(&handle, label);
        }
        let mut lines = vec![format!(
            "[{handle}] {} ({}), {}, updated {}",
            summary.title,
            summary.path,
            summary.source_name,
            summary.updated_at.get(..10).unwrap_or(&summary.updated_at)
        )];
        lines.push(format!("State: {}", state.replace('_', " ")));
        if let Some(found) = &lifecycle {
            if let Some(owner) = &found.owner {
                lines.push(format!("Owner: {}", owner.display_name));
            }
            if let Some(by) = &found.reviewed_by {
                lines.push(format!(
                    "Last reviewed by {}{}",
                    by.display_name,
                    found
                        .reviewed_at
                        .as_deref()
                        .map(|at| format!(" on {}", at.get(..10).unwrap_or(at)))
                        .unwrap_or_default()
                ));
            }
            if !found.review_note.trim().is_empty() {
                lines.push(format!("Review note: {}", shorten(found.review_note.trim(), 300)));
            }
            if let Some(newer) = &found.superseded_by_artifact_id {
                if let Ok(newer) = self.storage.get_artifact_summary(newer).await {
                    if newer.workspace_id == summary.workspace_id {
                        lines.push(format!("Superseded by {}", newer.path));
                    }
                }
            }
        }
        if let Ok(Some(assignment)) = self.storage.review_assignment("evidence", &summary.id).await {
            if let Some(reviewer) = &assignment.reviewer {
                lines.push(format!("Reviewer: {}", reviewer.display_name));
            }
            if let Some(due) = &assignment.next_review_at {
                lines.push(format!("Review due: {}", due.get(..10).unwrap_or(due)));
            }
        }
        // The digest says what the file is about before it is read (V0.14.159).
        if let Ok(Some(digest)) = self.storage.file_digest(&summary.id).await {
            let mut said = format!("Digest: {}", digest.summary);
            if !digest.key_terms.is_empty() {
                said.push_str(&format!("\nKey terms: {}", digest.key_terms.join(", ")));
            }
            lines.push(match untrusted_label(&summary.artifact_type, &summary.path) {
                Some(label) => quote_untrusted(label, &said),
                None => said,
            });
        }
        if let Ok(versions) = self.storage.list_artifact_versions(&summary.id).await {
            if let Some(current) = versions.iter().find(|version| version.is_current) {
                lines.push(format!("Version {} of {}", current.version, versions.len()));
            }
        }
        if let Ok(detail) = self.storage.get_artifact(&summary.id).await {
            if let Some(synced) = &detail.source_synced_at {
                lines.push(format!("Source last synced {}", synced.get(..10).unwrap_or(synced)));
            }
        }
        if let Ok(mentions) = self.artifact_mentions(&summary.id).await {
            if !mentions.mentioned_in.is_empty() || !mentions.mentions.is_empty() {
                lines.push(format!(
                    "Named by {} {}, names {}",
                    mentions.mentioned_in.len(),
                    plural(mentions.mentioned_in.len(), "file", "files"),
                    mentions.mentions.len()
                ));
            }
            if !mentions.thread.is_empty() {
                let mails = mentions
                    .thread
                    .iter()
                    .map(|mail| format!("{} ({})", mail.path, mail.label));
                let mails = mails.take(20).collect::<Vec<_>>().join("; ");
                lines.push(format!(
                    "One of {} messages of a thread, in order: {mails}",
                    mentions.thread.len()
                ));
            }
        }
        let tables = self.storage.artifact_tables(&summary.id).await.unwrap_or_default();
        let described: Vec<String> = tables.iter().map(super::tables::table_line).collect();
        if !described.is_empty() {
            let text = described.join("\n");
            lines.push(match untrusted_label(&summary.artifact_type, &summary.path) {
                Some(label) => quote_untrusted(label, &text),
                None => text,
            });
        }
        let handles = vec![handle];
        let mut for_model = bounded(&lines, TOOL_OUTPUT_CHARS);
        for_model.push_str(&self.partly_read_note(ledger, &handles).await);
        Ok(ToolOutput { for_model, handles })
    }

    /// What was said in the person's own earlier chats in this workspace (V0.9.52): each hit with the chat's title, date and link,
    /// what was asked, the matching part of the answer (quoted, since it is an earlier answer and not a source) and the files that
    /// answer named, which are still in the workspace and get handles. Another person's chats are never searched.
    pub(in crate::agent) async fn tool_search_chats(
        &self,
        ledger: &mut EvidenceLedger,
        user_id: &str,
        query: &str,
    ) -> Result<ToolOutput> {
        let Some(fts_query) = repomemo_retrieval::prepare_question_fts_query(query, &[]) else {
            return Ok(ToolOutput::text(
                "Say what to look for in your earlier chats.".to_owned(),
            ));
        };
        if user_id.is_empty() {
            return Ok(ToolOutput::text(
                "Your earlier chats are not available to this request.".to_owned(),
            ));
        }
        let hits = self
            .storage
            .search_agent_chats(user_id, ledger.workspace_id(), &fts_query, CHAT_HITS_MAX)
            .await?;
        if hits.is_empty() {
            return Ok(ToolOutput::text(format!(
                "None of your earlier chats in this workspace mention \"{query}\"."
            )));
        }
        let mut handles = Vec::new();
        let mut lines = Vec::new();
        for hit in &hits {
            let date = hit.created_at.get(..10).unwrap_or(&hit.created_at);
            let mut named = Vec::new();
            if let Ok(turn) = self.storage.get_agent_turn(&hit.turn_id).await {
                for file in turn.reply.files.iter().take(CHAT_FILES_MAX) {
                    // Only a file that still exists in this workspace, as it is now.
                    let Ok(current) = self.storage.get_artifact_summary(&file.id).await else {
                        continue;
                    };
                    if current.workspace_id != ledger.workspace_id() {
                        continue;
                    }
                    let handle = ledger.handle_for(
                        EvidenceKind::File,
                        &current.id,
                        None,
                        &current.title,
                        &current.path,
                        None,
                    );
                    named.push(format!("[{handle}] {}", current.path));
                    handles.push(handle);
                }
            }
            let answer = shorten(
                &hit.snippet.split_whitespace().collect::<Vec<_>>().join(" "),
                PASSAGE_CHARS,
            );
            let mut text = format!(
                "Chat \"{}\" on {date} (/cairn/{})
You asked: {}
{}",
                hit.conversation_title,
                hit.conversation_id,
                shorten(&hit.label, 200),
                quote_untrusted("an earlier answer in your chat", &answer)
            );
            if !named.is_empty() {
                text.push_str(&format!(
                    "
Files it named: {}",
                    named.join(", ")
                ));
            }
            lines.push(text);
        }
        Ok(ToolOutput {
            for_model: bounded(&lines, TOOL_OUTPUT_CHARS),
            handles,
        })
    }

    /// The workspace in a few lines: what it holds and in what state.
    pub(in crate::agent) async fn tool_workspace_brief(&self, ledger: &EvidenceLedger) -> Result<ToolOutput> {
        let workspace_id = ledger.workspace_id();
        let name = self
            .storage
            .list_workspaces()
            .await
            .ok()
            .and_then(|all| all.into_iter().find(|workspace| workspace.id == workspace_id))
            .map(|workspace| workspace.name)
            .unwrap_or_else(|| "this workspace".to_owned());
        let overview = self.storage.workspace_overview(workspace_id).await?;
        let states = self.lifecycle_by_file(workspace_id).await;
        let mut by_state = std::collections::BTreeMap::<String, usize>::new();
        for state in states.values() {
            *by_state.entry(state.replace('_', " ")).or_default() += 1;
        }
        let folders = self.storage.list_folders(workspace_id).await.unwrap_or_default();
        let mut lines = vec![format!(
            "{name}: {} {}, {} {} and {} {}.",
            overview.artifact_count,
            plural(overview.artifact_count as usize, "file", "files"),
            overview.chunk_count,
            plural(overview.chunk_count as usize, "indexed passage", "indexed passages"),
            overview.memory_card_count,
            plural(overview.memory_card_count as usize, "memory card", "memory cards"),
        )];
        if !by_state.is_empty() {
            lines.push(format!(
                "Reviewed files: {}.",
                by_state
                    .iter()
                    .map(|(state, count)| format!("{count} {state}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let mut top = folders
            .iter()
            .filter(|folder| folder.parent_id.is_none())
            .map(|folder| (folder.file_count, folder.name.as_str()))
            .collect::<Vec<_>>();
        top.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        if !top.is_empty() {
            lines.push(format!(
                "Top folders: {}.",
                top.iter()
                    .take(8)
                    .map(|(count, name)| format!("{name} ({count})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        Ok(ToolOutput::text(bounded(&lines, TOOL_OUTPUT_CHARS)))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_small_window_gets_fewer_passages() {
        assert_eq!(super::search_room(Some(4_096)), (3, 4_096));
        assert_eq!(super::search_room(Some(200_000)), (12, 12_000));
        assert_eq!(super::search_room(None), (12, 12_000));
    }

    use super::*;

    #[test]
    fn a_handle_is_the_same_each_time_and_new_for_new_things() {
        let mut ledger = EvidenceLedger::new("w1");
        let a = ledger.handle_for(EvidenceKind::Passage, "a1", Some("c1"), "A", "a.md", Some("active"));
        let b = ledger.handle_for(EvidenceKind::Passage, "a1", Some("c2"), "A", "a.md", Some("active"));
        let again = ledger.handle_for(EvidenceKind::Passage, "a1", Some("c1"), "A", "a.md", Some("active"));
        let file = ledger.handle_for(EvidenceKind::File, "a1", None, "A", "a.md", None);
        assert_eq!(
            (a.as_str(), b.as_str(), again.as_str(), file.as_str()),
            ("E1", "E2", "E1", "E3")
        );
        assert_eq!(ledger.items().len(), 3);
    }

    #[test]
    fn handles_are_looked_up_as_the_model_writes_them() {
        let mut ledger = EvidenceLedger::new("w1");
        ledger.handle_for(EvidenceKind::Passage, "a1", Some("c1"), "A", "a.md", None);
        assert_eq!(ledger.get("e1").map(|item| item.artifact_id.as_str()), Some("a1"));
        assert!(ledger.get("[E1]").is_some());
        assert!(ledger.get("E9").is_none());
        assert_eq!(ledger.get("E1").map(|item| item.workspace_id.as_str()), Some("w1"));
    }

    async fn core(label: &str) -> (RepoMemoCore, std::path::PathBuf) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let data_dir = std::env::temp_dir().join(format!("repomemo-atoms-{label}-{nanos}"));
        (RepoMemoCore::boot(data_dir.clone()).await.unwrap(), data_dir)
    }

    async fn note(core: &RepoMemoCore, workspace_id: &str, title: &str, text: &str) -> ArtifactSummary {
        let file = core
            .import_text(
                workspace_id.to_owned(),
                title.to_owned(),
                text.to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        file
    }

    #[test]
    fn sizes_read_and_read_back_the_way_people_write_them() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(812), "812 B");
        assert_eq!(human_size(4_300), "4.2 KB");
        assert_eq!(human_size(3 * 1024 * 1024), "3.0 MB");
        assert_eq!(size_argument(&json!({ "n": "500 KB" }), "n"), Ok(Some(512_000)));
        assert_eq!(size_argument(&json!({ "n": 2048 }), "n"), Ok(Some(2048)));
        assert_eq!(size_argument(&json!({ "n": "1.5 MB" }), "n"), Ok(Some(1_572_864)));
        assert!(size_argument(&json!({ "n": "big" }), "n").is_err());
        assert_eq!(
            date_argument(&json!({ "d": "2026-03-01" }), "d"),
            Ok(Some("2026-03-01".to_owned()))
        );
        assert!(date_argument(&json!({ "d": "last year" }), "d").is_err());
    }

    /// V0.9.140: a misspelled file name gets the right file among the candidates, with handles and the tools to try next, and an
    /// empty workspace says so.
    #[tokio::test]
    async fn a_miss_lists_the_closest_files_and_names_the_tool_to_try_next() {
        let (core, data_dir) = core("misses").await;
        let empty = core.create_workspace("Empty".to_owned()).await.unwrap();
        let mut ledger = EvidenceLedger::new(&empty.id);
        let nothing = core
            .tool_read_file(
                &mut ledger,
                &json!({ "file": "retry-polcy.md", "from_chunk": 0, "chunks": 1 }),
            )
            .await
            .unwrap();
        assert_eq!(nothing.for_model, "This workspace has no files yet.");

        let workspace = core.create_workspace("Misses".to_owned()).await.unwrap();
        note(
            &core,
            &workspace.id,
            "retry-policy.md",
            "# Retries

Retries wait twice as long.",
        )
        .await;
        note(
            &core,
            &workspace.id,
            "deploy-guide.md",
            "# Deploy

How to deploy.",
        )
        .await;
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let missed = core
            .tool_read_file(
                &mut ledger,
                &json!({ "file": "retry-polcy.md", "from_chunk": 0, "chunks": 1 }),
            )
            .await
            .unwrap();
        assert!(
            missed.for_model.contains("No file in this workspace is named like"),
            "{}",
            missed.for_model
        );
        assert!(
            missed.for_model.contains("[E1] retry-policy.md"),
            "{}",
            missed.for_model
        );
        assert!(!missed.for_model.contains("deploy-guide.md"), "{}", missed.for_model);
        assert!(missed.for_model.contains("query_files") && missed.for_model.contains("search_evidence"));
        // The handle it was given reads the file at once.
        let read = core
            .tool_read_file(&mut ledger, &json!({ "file": "E1", "from_chunk": 0, "chunks": 1 }))
            .await
            .unwrap();
        assert!(read.for_model.contains("twice as long"), "{}", read.for_model);
        // Facts about a missing file point the same way; a name nothing is close to says what to try.
        let facts = core.tool_file_facts(&mut ledger, "retry-polcy").await.unwrap();
        assert!(facts.for_model.contains("retry-policy.md"), "{}", facts.for_model);
        let far = core.tool_file_facts(&mut ledger, "zzzzqqqq").await.unwrap();
        assert!(
            far.for_model.contains("query_files") && !far.for_model.contains("closest files"),
            "{}",
            far.for_model
        );

        // The router's reply without a model names the same candidates.
        let reply = core.agent_find_files(&workspace.id, "retry-polcy").await.unwrap();
        assert!(
            reply.reply_markdown.contains("closest files are: retry-policy.md"),
            "{}",
            reply.reply_markdown
        );
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.9.137: "what is the largest file" is one call; a file in a closed folder never appears.
    #[tokio::test]
    async fn query_files_answers_the_largest_file_in_one_call_and_never_shows_a_closed_folder() {
        let (core, data_dir) = core("query-files").await;
        let workspace = core.create_workspace("Sizes".to_owned()).await.unwrap();
        note(&core, &workspace.id, "small.md", &"s".repeat(40)).await;
        note(&core, &workspace.id, "mid.md", &"m".repeat(900)).await;
        let big = note(&core, &workspace.id, "big.md", &"b".repeat(20_000)).await;
        let private = note(&core, &workspace.id, "private.md", &"p".repeat(90_000)).await;

        let mut ledger = EvidenceLedger::new(&workspace.id);
        let largest = core
            .tool_query_files(&mut ledger, &json!({ "sort": "size", "descending": true, "limit": 1 }))
            .await
            .unwrap();
        let first_line = largest.for_model.lines().next().unwrap();
        assert!(first_line.contains("private.md"), "{}", largest.for_model);
        assert!(
            largest.for_model.contains("Showing 1 of 4 files"),
            "{}",
            largest.for_model
        );
        assert_eq!(largest.handles.len(), 1);

        // Close the folder that holds the largest file: it is no longer listed, and the totals leave it out.
        let folder = core
            .storage
            .create_folder(&workspace.id, None, "Private", None)
            .await
            .unwrap();
        core.storage
            .set_artifact_folder(&private.id, Some(&folder.id))
            .await
            .unwrap();
        let policy: repomemo_storage::WorkspaceCairnPolicy =
            serde_json::from_value(json!({ "guardrails": { "closed_folder_ids": [folder.id] } })).unwrap();
        core.storage
            .save_workspace_cairn_settings(&workspace.id, 0, &policy, None)
            .await
            .unwrap();
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let largest = core
            .tool_query_files(&mut ledger, &json!({ "sort": "size", "limit": 1 }))
            .await
            .unwrap();
        assert!(
            largest.for_model.lines().next().unwrap().contains(&big.title),
            "{}",
            largest.for_model
        );
        assert!(!largest.for_model.contains("private.md"));
        assert!(
            largest.for_model.contains("Showing 1 of 3 files"),
            "{}",
            largest.for_model
        );

        // Dates, kinds and sizes narrow the list, and a request nothing matches says so.
        let none = core
            .tool_query_files(&mut ledger, &json!({ "modified_after": "2999-01-01" }))
            .await
            .unwrap();
        assert!(none.for_model.starts_with("No files match"), "{}", none.for_model);
        let pdfs = core
            .tool_query_files(&mut ledger, &json!({ "kinds": ["pdf"] }))
            .await
            .unwrap();
        assert!(pdfs.for_model.starts_with("No files match"), "{}", pdfs.for_model);
        let over = core
            .tool_query_files(&mut ledger, &json!({ "min_bytes": "10 KB" }))
            .await
            .unwrap();
        assert!(
            over.for_model.contains("big.md") && over.for_model.contains("Showing 1 of 1 file"),
            "{}",
            over.for_model
        );
        let wrong = core
            .tool_query_files(&mut ledger, &json!({ "sort": "colour" }))
            .await
            .unwrap();
        assert!(wrong.for_model.contains("sort must be"), "{}", wrong.for_model);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.9.138: which folder takes the most space is one call, and the filters apply before the grouping.
    #[tokio::test]
    async fn query_files_groups_by_folder_and_kind_with_counts_and_sizes() {
        let (core, data_dir) = core("query-groups").await;
        let workspace = core.create_workspace("Groups".to_owned()).await.unwrap();
        let docs = core
            .storage
            .create_folder(&workspace.id, None, "Docs", None)
            .await
            .unwrap();
        let media = core
            .storage
            .create_folder(&workspace.id, None, "Media", None)
            .await
            .unwrap();
        let deep = core
            .storage
            .create_folder(&workspace.id, Some(&media.id), "Raw", None)
            .await
            .unwrap();
        for (title, size, folder) in [
            ("a.md", 100, Some(&docs.id)),
            ("b.md", 200, Some(&docs.id)),
            ("c.md", 5_000, Some(&deep.id)),
            ("d.md", 700, None),
        ] {
            let file = note(&core, &workspace.id, title, &"x".repeat(size)).await;
            if let Some(folder) = folder {
                core.storage.set_artifact_folder(&file.id, Some(folder)).await.unwrap();
            }
        }
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let by_folder = core
            .tool_query_files(&mut ledger, &json!({ "group_by": "folder" }))
            .await
            .unwrap();
        let lines = by_folder.for_model.lines().collect::<Vec<_>>();
        // The deepest file counts under its top folder, and the largest group comes first.
        assert!(lines[0].starts_with("Media: 1 file"), "{}", by_folder.for_model);
        assert!(lines[1].starts_with("(no folder): 1 file"), "{}", by_folder.for_model);
        assert!(lines[2].starts_with("Docs: 2 files"), "{}", by_folder.for_model);
        assert!(lines[3].starts_with("3 groups over 4 files"), "{}", by_folder.for_model);
        // The filters narrow the files before they are grouped.
        let narrowed = core
            .tool_query_files(&mut ledger, &json!({ "group_by": "folder", "min_bytes": 150 }))
            .await
            .unwrap();
        assert!(
            narrowed.for_model.contains("Media: 1 file") && narrowed.for_model.contains("Docs: 1 file"),
            "{}",
            narrowed.for_model
        );
        assert!(
            narrowed.for_model.contains("3 groups over 3 files"),
            "{}",
            narrowed.for_model
        );
        let by_kind = core
            .tool_query_files(&mut ledger, &json!({ "group_by": "kind" }))
            .await
            .unwrap();
        assert!(
            by_kind.for_model.starts_with("Markdown files: 4 files"),
            "{}",
            by_kind.for_model
        );
        let wrong = core
            .tool_query_files(&mut ledger, &json!({ "group_by": "colour" }))
            .await
            .unwrap();
        assert!(wrong.for_model.contains("group_by must be"), "{}", wrong.for_model);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn the_atoms_read_one_workspace_and_name_what_they_show_with_stable_handles() {
        let (core, data_dir) = core("atoms").await;
        let here = core.create_workspace("Here".to_owned()).await.unwrap();
        let elsewhere = core.create_workspace("Elsewhere".to_owned()).await.unwrap();
        let retry = note(
            &core,
            &here.id,
            "retry-policy.md",
            "# Retries

Retries wait twice as long each time, at most five times.",
        )
        .await;
        note(
            &core,
            &elsewhere.id,
            "secret.md",
            "# Secret

The retries here are private to another workspace.",
        )
        .await;

        let mut ledger = EvidenceLedger::new(&here.id);
        let found = core
            .tool_search_evidence(&mut ledger, &json!({ "query": "retries", "limit": 5 }))
            .await
            .unwrap();
        assert!(found.for_model.contains("retry-policy.md"), "{}", found.for_model);
        assert!(!found.for_model.contains("secret.md"));
        assert!(found.handles.iter().all(|handle| handle.starts_with('E')));
        let first = found.handles[0].clone();
        let again = core
            .tool_search_evidence(&mut ledger, &json!({ "query": "retries", "limit": 5 }))
            .await
            .unwrap();
        assert_eq!(again.handles[0], first, "the same passage keeps its handle");

        // A file is read by name or by a handle it was shown with, and never from another workspace.
        let read = core
            .tool_read_file(
                &mut ledger,
                &json!({ "file": "retry-policy.md", "from_chunk": 0, "chunks": 3 }),
            )
            .await
            .unwrap();
        assert!(read.for_model.contains("twice as long"), "{}", read.for_model);
        assert!(read.for_model.chars().count() <= TOOL_OUTPUT_CHARS + 20);
        let by_handle = core
            .tool_read_file(&mut ledger, &json!({ "file": first, "from_chunk": 0, "chunks": 1 }))
            .await
            .unwrap();
        assert!(by_handle.for_model.contains("retry-policy.md"));
        let outside = core
            .tool_read_file(
                &mut ledger,
                &json!({ "file": "secret.md", "from_chunk": 0, "chunks": 1 }),
            )
            .await
            .unwrap();
        assert!(
            outside.for_model.contains("No file in this workspace"),
            "{}",
            outside.for_model
        );
        assert!(outside.handles.is_empty());
        assert!(ledger.items().iter().all(|item| item.workspace_id == here.id));

        let listed = core.tool_list_files(&mut ledger, "markdown files", 10).await.unwrap();
        assert!(listed.for_model.contains("retry-policy.md") && !listed.for_model.contains("secret.md"));

        let facts = core.tool_file_facts(&mut ledger, &retry.title).await.unwrap();
        assert!(facts.for_model.contains("State: active"), "{}", facts.for_model);
        assert!(facts.for_model.contains("Version 1 of 1"), "{}", facts.for_model);

        let brief = core.tool_workspace_brief(&ledger).await.unwrap();
        assert!(brief.for_model.starts_with("Here: 1 file"), "{}", brief.for_model);

        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.9: indentation, line breaks and table rows mean something, so they reach the model as they are in the file.
    #[tokio::test]
    async fn a_file_is_read_with_its_layout() {
        let (core, data_dir) = core("layout").await;
        let workspace = core.create_workspace("Layout".to_owned()).await.unwrap();
        let code =
            "    def due(self, days):\n        if days > 30:\n            return \"late\"\n\n        return \"open\"";
        let table = "| Site | Start |\n|---|---|\n| Metz | March |";
        let source = core
            .import_text(
                workspace.id.clone(),
                "invoice.py".to_owned(),
                format!("class Invoice:\n{code}\n"),
                None,
            )
            .await
            .unwrap();
        core.index_artifact(source.id).await.unwrap();
        note(&core, &workspace.id, "sites.md", &format!("# Sites\n\n{table}\n")).await;
        let mut ledger = EvidenceLedger::new(&workspace.id);
        for (file, expected) in [("invoice.py", code), ("sites.md", table)] {
            let read = core
                .tool_read_file(&mut ledger, &json!({ "file": file, "from_chunk": 0, "chunks": 6 }))
                .await
                .unwrap();
            assert!(read.for_model.contains(expected), "{}", read.for_model);
        }
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.10: a long file read page by page gives every passage once, however few fit on a page.
    #[tokio::test]
    async fn a_long_file_is_read_page_by_page_without_a_gap() {
        let (core, data_dir) = core("pages").await;
        let workspace = core.create_workspace("Pages".to_owned()).await.unwrap();
        let text: String = (0..30)
            .map(|part| format!("# Part {part}\n\nmark{part}. {}\n\n", "Some words here. ".repeat(90)))
            .collect();
        note(&core, &workspace.id, "long.md", &text).await;
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let (mut from, mut read, mut handles) = (0, String::new(), Vec::new());
        loop {
            let page = core
                .tool_read_file(
                    &mut ledger,
                    &json!({ "file": "long.md", "from_chunk": from, "chunks": READ_FILE_CHUNKS_MAX }),
                )
                .await
                .unwrap();
            assert!(page.for_model.chars().count() <= TOOL_OUTPUT_CHARS);
            for handle in &page.handles {
                assert!(
                    page.for_model.contains(&format!("[{handle}]")),
                    "{handle} was not shown"
                );
            }
            read.push_str(&page.for_model);
            handles.extend(page.handles);
            let Some(next) = page.for_model.split("from_chunk=").nth(1) else {
                break;
            };
            from = next.trim_end_matches(".)").parse().unwrap();
        }
        for part in 0..30 {
            assert_eq!(read.matches(&format!("mark{part}. ")).count(), 1, "part {part}");
        }
        let all = handles.len();
        handles.sort();
        handles.dedup();
        assert_eq!(handles.len(), all);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.18: the rows are added up here, and none is sent to a model.
    #[tokio::test]
    async fn a_sum_over_twenty_thousand_rows_is_right() {
        let (core, data_dir) = core("tables").await;
        let workspace = core.create_workspace("Tables".to_owned()).await.unwrap().id;
        let cell = |column: &str, row: usize, kind: &str, value: &str| {
            format!("<c r=\"{column}{row}\"{kind}><v>{value}</v></c>")
        };
        let mut rows = format!(
            "<row r=\"1\">{}{}{}</row>",
            cell("A", 1, " t=\"str\"", "Code"),
            cell("B", 1, " t=\"str\"", "Amount"),
            cell("C", 1, " t=\"str\"", "Paid")
        );
        for row in 2..=20_001 {
            rows.push_str(&format!(
                "<row r=\"{row}\">{}{}{}</row>",
                cell("A", row, " t=\"str\"", &format!("{row:06}")),
                cell("B", row, "", "0.1"),
                cell("C", row, " t=\"b\"", "1")
            ));
        }
        let part = |name: &str, text: String| (name.to_owned(), text);
        let bytes = crate::agent::tools::tables::made_files::stored_zip(&[
            part(
                "xl/workbook.xml",
                "<workbook><sheets><sheet name=\"Sales\" sheetId=\"1\" r:id=\"r\"/></sheets></workbook>".to_owned(),
            ),
            part(
                "xl/_rels/workbook.xml.rels",
                "<Relationships><Relationship Id=\"r\" Target=\"worksheets/sheet1.xml\"/></Relationships>".to_owned(),
            ),
            part(
                "xl/worksheets/sheet1.xml",
                format!("<worksheet><sheetData>{rows}</sheetData></worksheet>"),
            ),
        ]);
        let file = core
            .import_upload(workspace.clone(), "sales.xlsx".to_owned(), bytes, None)
            .await
            .unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        let facts = core
            .tool_file_facts(&mut EvidenceLedger::new(&workspace), "sales.xlsx")
            .await
            .unwrap()
            .for_model;
        assert!(
            facts.contains("Sheet Sales: 20000 rows after the header. Columns: Code (text); Amount (number, 20000 values, sum 2000, from 0.1 to 0.1); Paid (yes or no)"),
            "{facts}"
        );
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.17: a search says which files it does not see, and an answer that rests on a partly read file says so.
    #[tokio::test]
    async fn what_a_search_cannot_see_is_said() {
        let (core, data_dir) = core("unseen").await;
        let workspace = core.create_workspace("Unseen".to_owned()).await.unwrap().id;
        let read = note(&core, &workspace, "sales.md", "# Sales\n\nThe north sold most.").await;
        let reading = repomemo_domain::DocumentReading {
            left_out: vec!["Sheet North: rows after the first 50,000 of 70,000 were not read.".to_owned()],
            ..Default::default()
        };
        let facts = repomemo_domain::DocumentFacts {
            reading: Some(reading),
            ..Default::default()
        };
        core.storage.set_document_facts(&read.id, Some(&facts)).await.unwrap();
        for title in ["later", "broken", "private"] {
            let file = core
                .import_text(workspace.clone(), title.to_owned(), title.to_owned(), None)
                .await
                .unwrap();
            if title == "broken" {
                core.storage
                    .record_index_failure(&file.id, "It is damaged.", 1)
                    .await
                    .unwrap();
            }
            if title == "private" {
                let folder = core
                    .storage
                    .create_folder(&workspace, None, "Vault", None)
                    .await
                    .unwrap();
                core.storage
                    .set_artifact_folder(&file.id, Some(&folder.id))
                    .await
                    .unwrap();
                let policy = json!({ "guardrails": { "closed_folder_ids": [folder.id] } });
                let policy: repomemo_storage::WorkspaceCairnPolicy = serde_json::from_value(policy).unwrap();
                core.storage
                    .save_workspace_cairn_settings(&workspace, 0, &policy, None)
                    .await
                    .unwrap();
            }
        }
        let mut ledger = EvidenceLedger::new(&workspace);
        for query in ["north", "nothing like this"] {
            let found = core
                .tool_search_evidence(&mut ledger, &json!({ "query": query }))
                .await
                .unwrap()
                .for_model;
            assert!(
                found.contains("broken.txt (could not be indexed: It is damaged.)"),
                "{found}"
            );
            assert!(
                found.contains("later.txt (waiting to be indexed)") && !found.contains("private"),
                "{found}"
            );
            assert_eq!(
                found.contains("rows after the first 50,000"),
                query == "north",
                "{found}"
            );
        }
        let page = core
            .tool_read_file(&mut EvidenceLedger::new(&workspace), &json!({ "file": "sales.md" }))
            .await
            .unwrap();
        assert!(
            page.for_model.contains("sales.md was read in part"),
            "{}",
            page.for_model
        );
        let empty = core
            .tool_read_file(&mut ledger, &json!({ "file": "broken.txt" }))
            .await
            .unwrap();
        assert!(
            empty.for_model.contains("could not be indexed: It is damaged."),
            "{}",
            empty.for_model
        );
        let checked = crate::agent::ledger::check_answer(&ledger, "The north sold most [E1].", false);
        assert!(
            checked.warnings[0].starts_with("sales.md was read in part"),
            "{:?}",
            checked.warnings
        );
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.15: "what did the accepted decisions of March say" is one search, and a filter that means nothing here says what there is.
    #[tokio::test]
    async fn a_search_is_narrowed_by_decision_day_language_and_state() {
        let (core, data_dir) = core("filters").await;
        let workspace = core.create_workspace("Filters".to_owned()).await.unwrap();
        for (title, status, day) in [
            ("march.md", "accepted", "2026-03-10"),
            ("april.md", "accepted", "2026-04-02"),
            ("idea.md", "proposed", "2026-03-12"),
        ] {
            let file = note(
                &core,
                &workspace.id,
                title,
                &format!("# Queue\n\nSaid on {day} and {status}: the queue keeps mail for a day."),
            )
            .await;
            let record = json!({ "status": status, "decided_on": day, "deciders": [], "origin": "person" });
            let record = serde_json::from_value(record).unwrap();
            core.storage.set_decision_by_person(&file.id, &record).await.unwrap();
        }
        let person = core
            .storage
            .create_user("owner@example.com", "Owner", "hash")
            .await
            .unwrap();
        let verified = note(&core, &workspace.id, "facts.md", "# Queue\n\nThe queue is on port 25.").await;
        core.storage
            .save_artifact_lifecycle(
                &verified.id,
                &person.id,
                repomemo_storage::SaveArtifactLifecycle {
                    status: "verified".to_owned(),
                    owner_user_id: None,
                    review_note: String::new(),
                    superseded_by_artifact_id: None,
                },
            )
            .await
            .unwrap();
        let mut ledger = EvidenceLedger::new(&workspace.id);
        for (filters, expected) in [
            (json!({}), vec!["april", "facts", "idea", "march"]),
            (
                json!({ "decision": "accepted", "after": "2026-03-01", "before": "2026-03-31" }),
                vec!["march"],
            ),
            (json!({ "decision": "accepted" }), vec!["april", "march"]),
            (json!({ "state": "verified" }), vec!["facts"]),
            (json!({ "after": "2999-01-01" }), vec![]),
            (json!({ "language": "markdown", "state": "verified" }), vec!["facts"]),
        ] {
            let mut arguments = filters.clone();
            arguments["query"] = json!("queue");
            let found = core
                .tool_search_evidence(&mut ledger, &arguments)
                .await
                .unwrap()
                .for_model;
            let named: Vec<&str> = ["april", "facts", "idea", "march"]
                .into_iter()
                .filter(|name| found.contains(&format!("{name}.md")))
                .collect();
            assert_eq!(named, expected, "{filters}: {found}");
        }
        for (filters, said) in [
            (json!({ "source": "jira" }), "The sources are: "),
            (json!({ "language": "cobol" }), "The languages are: Markdown"),
            (json!({ "state": "fresh" }), "state must be one of"),
            (json!({ "after": "March" }), "after must be a date"),
            (json!({ "decision": "rejected" }), "No decision is rejected"),
        ] {
            let mut arguments = filters.clone();
            arguments["query"] = json!("queue");
            let found = core
                .tool_search_evidence(&mut ledger, &arguments)
                .await
                .unwrap()
                .for_model;
            assert!(found.contains(said), "{filters}: {found}");
        }
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.12: a named place is read as if it were the whole file, page by page.
    #[tokio::test]
    async fn a_named_part_of_a_file_is_read_alone() {
        let (core, data_dir) = core("part").await;
        let workspace = core.create_workspace("Part".to_owned()).await.unwrap();
        let text: String = (1..=300).map(|line| format!("line number {line}\n")).collect();
        note(&core, &workspace.id, "log.md", &text).await;
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let lines = json!({ "file": "log.md", "part": "lines 120-180" });
        let read = core.tool_read_file(&mut ledger, &lines).await.unwrap().for_model;
        assert!(read.contains("number 120\n") && read.contains("number 180"), "{read}");
        assert!(!read.contains("number 119\n") && !read.contains("number 181"), "{read}");
        let first = json!({ "file": "log.md", "part": "lines 1-300", "chunks": 1 });
        let read = core.tool_read_file(&mut ledger, &first).await.unwrap().for_model;
        assert!(read.contains("with the same part and from_chunk=1"), "{read}");
        let around = json!({ "file": "log.md", "part": "around E1" });
        assert_eq!(
            core.tool_read_file(&mut ledger, &around).await.unwrap().handles.len(),
            3
        );
        note(
            &core,
            &workspace.id,
            "guide.md",
            "# Guide\n\nStart.\n\n## Install\n\nRun it.\n",
        )
        .await;
        let outline = json!({ "file": "guide.md", "part": "outline" });
        let read = core.tool_read_file(&mut ledger, &outline).await.unwrap().for_model;
        assert!(read.contains("Install (lines 5-7, from_chunk=1)"), "{read}");
        for (part, said) in [("the end", "is not a part of a file"), ("page 2", "has no pages")] {
            let wrong = json!({ "file": "log.md", "part": part });
            let read = core.tool_read_file(&mut ledger, &wrong).await.unwrap().for_model;
            assert!(read.contains(said), "{read}");
        }
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.14.11: a passage that fits is not cut, and one longer than a page is read to its last line, over as many pages as it takes.
    #[tokio::test]
    async fn a_long_passage_is_read_to_its_end() {
        let (core, data_dir) = core("long-passage").await;
        let workspace = core.create_workspace("Long".to_owned()).await.unwrap();
        let file = note(&core, &workspace.id, "rates.md", "short").await;
        let rows =
            |count: usize| -> String { (0..count).map(|row| format!("    rate({row}, \"région\")\n")).collect() };
        let texts = [rows(140), rows(600), "the end".to_owned()];
        let passages = texts.iter().enumerate().map(|(at, text)| repomemo_domain::Chunk {
            id: format!("rates-{at}"),
            artifact_id: file.id.clone(),
            workspace_id: workspace.id.clone(),
            chunk_index: at as i64,
            text: text.clone(),
            token_count: None,
            start_line: None,
            end_line: None,
            heading_path: None,
            content_hash: String::new(),
            embedding_status: "not_configured".to_owned(),
            metadata: json!({}),
        });
        let storage = core.storage();
        storage
            .replace_artifact_index(&file.id, passages.collect(), Vec::new(), 0)
            .await
            .unwrap();
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let first = core
            .tool_read_file(&mut ledger, &json!({ "file": "rates.md" }))
            .await
            .unwrap();
        assert!(
            first.for_model.contains(texts[0].trim_end()),
            "a passage that fits is whole"
        );

        let (mut read, mut place, mut pages) = (String::new(), json!({ "file": "rates.md", "from_chunk": 1 }), 0);
        loop {
            let page = core.tool_read_file(&mut ledger, &place).await.unwrap().for_model;
            assert!(page.chars().count() <= TOOL_OUTPUT_CHARS);
            pages += 1;
            read.push_str(page.split_once("]\n").unwrap().1);
            let Some(more) = read.find("\n(More: this chunk goes on") else {
                break;
            };
            let from = read[more..].split("from_char=").nth(1).unwrap().trim_end_matches(".)");
            place["from_char"] = from.parse::<usize>().unwrap().into();
            read.truncate(more);
        }
        assert!(pages > 2, "{pages}");
        assert!(read.starts_with(texts[1].trim_end()), "{read}");
        assert!(read.contains("the end"));
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[test]
    fn output_is_cut_at_its_bound_and_counts_what_is_left_out() {
        let lines = (1..=10)
            .map(|n| format!("line {n} {}", "x".repeat(20)))
            .collect::<Vec<_>>();
        let text = bounded(&lines, 100);
        assert!(text.chars().count() <= 100 + "\n… 10 more".len());
        assert!(text.contains("line 1"));
        assert!(text.contains("more"));
        assert_eq!(bounded(&lines[..2], 1_000), format!("{}\n{}", lines[0], lines[1]));
        let long = vec!["y".repeat(500)];
        assert!(bounded(&long, 50).chars().count() <= 50);
    }
    /// V0.11.300: the decisions tool lists the accepted decision before the one it replaced, says what replaced what, and never shows a
    /// decision in a closed folder.
    #[tokio::test]
    async fn list_decisions_puts_the_accepted_decision_first_and_hides_a_closed_folder() {
        let (core, data_dir) = core("list-decisions").await;
        let workspace = core.create_workspace("Decisions".to_owned()).await.unwrap();
        let old = note(&core, &workspace.id, "Use SQLite.md", "Status: Accepted").await;
        let new = note(&core, &workspace.id, "Use Postgres.md", "Status: Accepted").await;
        let secret = note(&core, &workspace.id, "Use a vault.md", "Status: Accepted").await;
        for (file, status) in [(&old, "accepted"), (&new, "accepted"), (&secret, "accepted")] {
            let record = repomemo_domain::DecisionRecord {
                status: status.to_owned(),
                decided_on: Some("2026-03-01".to_owned()),
                deciders: vec!["Ana".to_owned()],
                origin: "person".to_owned(),
            };
            core.storage.set_decision_by_person(&file.id, &record).await.unwrap();
        }
        core.storage.supersede_artifact(&old.id, &new.id, None).await.unwrap();

        let mut ledger = EvidenceLedger::new(&workspace.id);
        let listed = core.tool_list_decisions(&mut ledger, "", "").await.unwrap();
        let lines = listed.for_model.lines().collect::<Vec<_>>();
        assert!(
            lines[1].contains("Use Postgres.md") && lines[1].contains("replaces Use SQLite.md"),
            "{}",
            listed.for_model
        );
        assert!(
            lines.iter().any(|line| line.contains("Use SQLite.md")
                && line.contains("superseded")
                && line.contains("replaced by Use Postgres.md")),
            "{}",
            listed.for_model
        );
        let only = core.tool_list_decisions(&mut ledger, "superseded", "").await.unwrap();
        assert!(
            only.for_model.starts_with("1 decision:") && only.for_model.contains("Use SQLite.md"),
            "{}",
            only.for_model
        );

        let folder = core
            .storage
            .create_folder(&workspace.id, None, "Vault", None)
            .await
            .unwrap();
        core.storage
            .set_artifact_folder(&secret.id, Some(&folder.id))
            .await
            .unwrap();
        let policy: repomemo_storage::WorkspaceCairnPolicy =
            serde_json::from_value(json!({ "guardrails": { "closed_folder_ids": [folder.id] } })).unwrap();
        core.storage
            .save_workspace_cairn_settings(&workspace.id, 0, &policy, None)
            .await
            .unwrap();
        let mut ledger = EvidenceLedger::new(&workspace.id);
        let listed = core.tool_list_decisions(&mut ledger, "", "").await.unwrap();
        assert!(!listed.for_model.contains("vault"), "{}", listed.for_model);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}
