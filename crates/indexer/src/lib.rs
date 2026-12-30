use anyhow::Result;
use repomemo_domain::{ArtifactSummary, ArtifactType, Chunk, Symbol, SymbolKind};
use repomemo_ingestion::read_document;
use serde_json::json;
use sha2::{Digest, Sha256};
use tree_sitter::{Language, Node, Parser, Tree};

const MARKDOWN_TARGET_CHARS: usize = 1_600;
const TEXT_WINDOW_LINES: usize = 100;
/// A line window is also cut at about this many characters, so a document whose paragraphs are single long lines does not become
/// passages of tens of thousands of characters that meaning search and answers cannot read.
const TEXT_WINDOW_CHARS: usize = 1_800;
const CODE_TARGET_CHARS: usize = 1_800;
/// Code units larger than this are split along their own structure (methods of
/// a class, items of an impl block) instead of being kept whole.
const CODE_SPLIT_CHARS: usize = 3_600;
const CODE_MAX_NESTING: usize = 3;
/// How deep in a syntax tree a declaration is looked for. Finding what is around one takes longer the deeper it is.
const SYMBOL_MAX_DEPTH: usize = 500;
/// The rows of a spreadsheet in one passage: this many, or about this many characters, whichever comes first.
const SHEET_ROWS: usize = 40;
const SHEET_TARGET_CHARS: usize = 1_600;
/// The header repeated above each passage is cut to this many characters.
const SHEET_HEADER_CHARS: usize = 600;

/// Version of the chunking and symbol logic. Bump it whenever a change would
/// produce different chunks, so stored indexes are refreshed in the background.
/// Chunks whose text is unchanged keep their identity when re-indexed.
mod languages;
mod links;
mod outline;
mod transcript;
pub use links::{extract_links, import_links, DocumentLink};
pub use transcript::transcript_passages;

pub const INDEXER_VERSION: i64 = 20;

/// What each indexer version changed (V0.14.142): the extensions whose reading differs, or none for every file; a file without
/// an extension goes by its name. A bump of
/// [`INDEXER_VERSION`] adds its line here; a version with no line is taken to have changed everything.
const CHANGED_FORMATS: &[(i64, &[&str])] = &[
    (19, &[]),
    // Long lines of code are cut, and files that nest thousands of levels deep are read.
    (
        20,
        &[
            "rs",
            "ts",
            "tsx",
            "js",
            "jsx",
            "vue",
            "svelte",
            "astro",
            "py",
            "go",
            "java",
            "cs",
            "php",
            "c",
            "h",
            "cc",
            "cpp",
            "cxx",
            "hpp",
            "hh",
            "rb",
            "kt",
            "kts",
            "swift",
            "scala",
            "sh",
            "bash",
            "ps1",
            "css",
            "tf",
            "dart",
            "lua",
            "ex",
            "exs",
            "mjs",
            "cjs",
            "mts",
            "cts",
            "sql",
            "proto",
            "graphql",
            "gql",
            "yaml",
            "yml",
            "json",
            "dockerfile",
            "makefile",
            "gnumakefile",
        ],
    ),
];

/// Whether a file read by version `since` would be read differently now.
pub fn reading_changed(since: i64, path: &str) -> bool {
    changed_in(CHANGED_FORMATS, INDEXER_VERSION, since, path)
}

fn changed_in(changes: &[(i64, &[&str])], current: i64, since: i64, path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let format = name
        .rsplit_once('.')
        .map_or(name, |(_, extension)| extension)
        .to_ascii_lowercase();
    (since + 1..=current).any(
        |version| match changes.iter().find(|(changed, _)| *changed == version) {
            Some((_, formats)) => formats.is_empty() || formats.contains(&format.as_str()),
            None => true,
        },
    )
}

#[cfg(test)]
mod reading_tests {
    use super::*;

    #[test]
    fn a_version_that_changed_one_format_leaves_the_others() {
        let changes: &[(i64, &[&str])] = &[(20, &["pdf"])];
        assert!(changed_in(changes, 20, 19, "docs/plan.PDF"));
        assert!(!changed_in(changes, 20, 19, "src/main.rs"));
        assert!(
            changed_in(changes, 20, 18, "src/main.rs"),
            "version 19 has no line here: everything"
        );
    }

    #[test]
    fn every_file_cut_along_its_declarations_is_read_again_since_version_19() {
        for path in [
            "src/main.rs",
            "web/build.mjs",
            "db/schema.SQL",
            ".github/workflows/ci.yml",
            "docker/Dockerfile",
            "api/port.proto",
        ] {
            assert!(reading_changed(19, path), "{path}");
        }
        assert!(!reading_changed(19, "docs/plan.pdf") && !reading_changed(19, "v1.2/LICENSE"));
    }
}

#[derive(Debug, Clone)]
pub struct IndexArtifactOutput {
    pub chunks: Vec<Chunk>,
    pub symbols: Vec<Symbol>,
    pub warnings: Vec<String>,
    /// How much of a document was read (V0.14.16); nothing for other files.
    pub reading: Option<repomemo_domain::DocumentReading>,
    /// The sheets of a workbook (V0.14.18).
    pub tables: Vec<repomemo_domain::SheetTable>,
}

#[derive(Debug, Clone)]
struct Line {
    number: i64,
    text: String,
}

#[derive(Debug, Clone)]
struct MarkdownSection {
    heading_path: Vec<String>,
    lines: Vec<Line>,
}

pub fn index_artifact(summary: &ArtifactSummary, bytes: &[u8]) -> Result<IndexArtifactOutput> {
    if matches!(summary.artifact_type, ArtifactType::Image) {
        // Nothing is decoded from the picture here. Its name and path are indexed so it can be found by them (V0.6.21);
        // a vision provider, when one is enabled, replaces this with a description of what the picture shows.
        let mut output = index_image_metadata(summary);
        output.warnings.push(
            "Images are not decoded as text. Run visual analysis with a vision-capable AI provider to make their content searchable."
                .to_owned(),
        );
        return Ok(output);
    }

    if repomemo_ingestion::is_recording(std::path::Path::new(&summary.path)) {
        return Ok(index_recording_metadata(summary));
    }

    if repomemo_ingestion::is_archive(std::path::Path::new(&summary.path)) {
        // An archive is found by its name and by the names of what it holds.
        let entries = repomemo_ingestion::archive_entries(bytes).unwrap_or_default();
        let names = entries
            .iter()
            .take(500)
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>();
        let mut output = index_recording_metadata(summary);
        for chunk in &mut output.chunks {
            chunk.heading_path = Some("Files in the archive".to_owned());
            chunk.text = format!(
                "Archive {}. File {}.\n{}",
                summary.title,
                summary.path,
                names.join("\n")
            );
            chunk.content_hash = content_hash(chunk.text.as_bytes());
            chunk.token_count = Some(estimate_tokens(&chunk.text));
            chunk.metadata = json!({ "source_path": summary.path, "representation": "archive_listing" });
        }
        return Ok(output);
    }

    let mut warnings = Vec::new();
    let (mut reading, mut tables) = (None, Vec::new());
    // A page or an XML file in a repository is its source (V0.14.46).
    let read = match summary.artifact_type {
        ArtifactType::CodeFile => None,
        _ => read_document(std::path::Path::new(&summary.path), bytes)?,
    };
    let text = match read {
        Some(read) => {
            reading = Some(read.reading);
            tables = read.tables;
            warnings.push("Document text was extracted locally for indexing.".to_owned());
            read.text
        }
        None => match repomemo_domain::decode_text(bytes) {
            Some(text) => text.into_owned(),
            None => {
                warnings.push("The file is not text; what can be read of it was indexed.".to_owned());
                String::from_utf8_lossy(bytes).into_owned()
            }
        },
    };

    if text.trim().is_empty() {
        return Ok(IndexArtifactOutput {
            chunks: Vec::new(),
            symbols: Vec::new(),
            warnings,
            reading,
            tables,
        });
    }

    let tree = match tree_sitter_language(summary) {
        Some(language) => match parse_tree(&language, &script_of(summary, &text)) {
            Ok(tree) => Some(tree),
            Err(error) => {
                warnings.push(format!("Symbol indexing was skipped: {error}"));
                None
            }
        },
        None => None,
    };

    let outline = outline::declared(&summary.path, summary.language.as_deref().unwrap_or_default(), &text);

    // A decision or a runbook may be a Word or plain text file, which is cut as one.
    let is_markdown = matches!(summary.artifact_type, ArtifactType::MarkdownDoc | ArtifactType::Note)
        || (matches!(summary.artifact_type, ArtifactType::Decision | ArtifactType::Runbook)
            && !has_extension(&summary.path, &["doc", "docx", "txt"]))
        || matches!(summary.language.as_deref(), Some("Markdown"))
        // Read with their headings marked: a Word document (V0.11.279), and a OneNote section, by page (V0.14.37).
        || has_extension(&summary.path, OUTLINED);
    let chunks = if has_extension(&summary.path, &["xlsx", "xlsm", "xls", "csv", "tsv", "ods"]) {
        chunk_sheets(summary, &text)
    } else if let Some(slides) = has_extension(&summary.path, &["pptx", "odp"])
        .then(|| slide_sections(&text))
        .flatten()
    {
        chunk_located(summary, slides)
    } else if has_extension(&summary.path, &["pdf"]) {
        chunk_located(summary, page_sections(&text))
    } else if has_extension(&summary.path, &["eml", "msg"]) {
        chunk_located(summary, mail_sections(&text))
    } else if is_markdown {
        chunk_markdown(summary, &text)
    } else {
        chunk_code_by_structure(summary, &text, tree.as_ref(), &outline)
            .unwrap_or_else(|| chunk_by_line_windows(summary, &text))
    };

    let symbols = match &tree {
        Some(tree) => symbols_from_tree(tree, summary, &text),
        None => symbols_from_outline(&outline, summary, &text),
    };

    // The words inside a passage's identifiers are searched beside its text (V0.11.285).
    let mut chunks = chunks;
    for chunk in &mut chunks {
        if let Some(words) = identifier_words(&chunk.text) {
            chunk.metadata["identifiers"] = json!(words);
        }
    }

    if let Some(first) = chunks.first_mut().filter(|_| is_generated(summary, &text)) {
        first.metadata["generated"] = json!("yes");
    }

    Ok(IndexArtifactOutput {
        chunks,
        symbols,
        warnings,
        reading,
        tables,
    })
}

/// Turns a vision model's faithful description into the single searchable representation
/// for an image. Images deliberately have no line chunks or symbol index.
/// The one passage an image has before anything describes it: its name, path and type. It is what makes a screenshot
/// findable by name without any AI, and it says on its face that nothing from the picture itself is searchable.
pub fn index_recording_metadata(summary: &ArtifactSummary) -> IndexArtifactOutput {
    // A recording is found by its name until it is transcribed.
    let text = format!("Recording {}. File {}.", summary.title, summary.path);
    let mut output = index_image_metadata(summary);
    for chunk in &mut output.chunks {
        chunk.heading_path = Some("Recording details".to_owned());
        chunk.content_hash = content_hash(text.as_bytes());
        chunk.token_count = Some(estimate_tokens(&text));
        chunk.metadata = json!({ "source_path": summary.path, "representation": "recording_metadata" });
        chunk.text = text.clone();
    }
    output
}

pub fn index_image_metadata(summary: &ArtifactSummary) -> IndexArtifactOutput {
    let text = format!(
        "Image {}. File {}. Type {}. No text has been read from the picture, so it can be found by its name and path only.",
        summary.title,
        summary.path,
        summary.mime_type.as_deref().unwrap_or("image"),
    );
    let chunk = Chunk {
        id: String::new(),
        artifact_id: summary.id.clone(),
        workspace_id: summary.workspace_id.clone(),
        chunk_index: 0,
        token_count: Some(estimate_tokens(&text)),
        start_line: None,
        end_line: None,
        heading_path: Some("Image details".to_owned()),
        content_hash: content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: json!({
            "source_path": summary.path,
            "mime_type": summary.mime_type,
            "artifact_type": "image",
            "representation": "image_metadata",
        }),
        text,
    };
    IndexArtifactOutput {
        chunks: vec![chunk],
        symbols: Vec::new(),
        warnings: Vec::new(),
        reading: None,
        tables: Vec::new(),
    }
}

pub fn index_image_description(summary: &ArtifactSummary, description: &str) -> IndexArtifactOutput {
    let text = description.trim();
    if text.is_empty() {
        return IndexArtifactOutput {
            chunks: Vec::new(),
            symbols: Vec::new(),
            warnings: vec!["The vision provider returned no usable image description.".to_owned()],
            reading: None,
            tables: Vec::new(),
        };
    }

    let chunk = Chunk {
        id: String::new(),
        artifact_id: summary.id.clone(),
        workspace_id: summary.workspace_id.clone(),
        chunk_index: 0,
        token_count: Some(estimate_tokens(text)),
        start_line: None,
        end_line: None,
        heading_path: Some("Visual description".to_owned()),
        content_hash: content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: json!({
            "source_path": summary.path,
            "mime_type": summary.mime_type,
            "artifact_type": "image",
            "representation": "visual_description",
            "derived_from": "image"
        }),
        text: text.to_owned(),
    };

    IndexArtifactOutput {
        chunks: vec![chunk],
        symbols: Vec::new(),
        warnings: Vec::new(),
        reading: None,
        tables: Vec::new(),
    }
}

/// The passages of a scanned PDF from what a vision model read in it, whose pages start with a line `[page]` (V0.13.48). Each says its
/// page, as in a PDF that has text.
pub fn index_scan(summary: &ArtifactSummary, text: &str) -> IndexArtifactOutput {
    let text = text.trim();
    let text = text.strip_prefix("[page]").unwrap_or(text);
    let pages = text
        .lines()
        .map(|line| if line.trim() == "[page]" { "\u{c}" } else { line })
        .collect::<Vec<_>>()
        .join("\n");
    let mut chunks = chunk_located(summary, page_sections(&pages));
    for chunk in &mut chunks {
        chunk.metadata["representation"] = json!("scan_read_by_model");
    }
    IndexArtifactOutput {
        chunks,
        symbols: Vec::new(),
        warnings: Vec::new(),
        reading: None,
        tables: Vec::new(),
    }
}

/// Adds the pages that text recognition read to a PDF's passages, each where its page stands (V0.14.22). Their lines are not those of
/// the file's own text, so they carry no line numbers.
pub fn add_recognized_pages(
    summary: &ArtifactSummary,
    output: &mut IndexArtifactOutput,
    pages: &[(u32, repomemo_ingestion::RecognizedText)],
) {
    for (page, read) in pages {
        for mut chunk in chunk_located(summary, vec![(format!("Page {page}"), numbered_lines(&read.text))]) {
            (chunk.start_line, chunk.end_line) = (None, None);
            chunk.metadata["representation"] = json!("recognized_text");
            chunk.metadata["confidence"] = json!(read.confidence);
            output.chunks.push(chunk);
        }
    }
    output.chunks.sort_by_key(page_of);
    for (index, chunk) in output.chunks.iter_mut().enumerate() {
        chunk.chunk_index = index as i64;
    }
}

/// The words that text recognition read in a picture, beside its details or its description (V0.14.23). A photo gives a few letters
/// at random, so what is not words is left out.
pub fn add_recognized_picture(
    summary: &ArtifactSummary,
    output: &mut IndexArtifactOutput,
    read: &repomemo_ingestion::RecognizedText,
) {
    let words = read.text.split_whitespace();
    let words = words.filter(|word| word.chars().filter(|c| c.is_alphanumeric()).count() >= 3);
    if read.confidence < 50 || words.count() < 2 {
        return;
    }
    for mut chunk in chunk_located(summary, vec![(TEXT_IN_PICTURE.to_owned(), numbered_lines(&read.text))]) {
        (chunk.start_line, chunk.end_line) = (None, None);
        chunk.chunk_index = output.chunks.len() as i64;
        chunk.metadata["representation"] = json!("recognized_text");
        chunk.metadata["confidence"] = json!(read.confidence);
        output.chunks.push(chunk);
    }
}

const TEXT_IN_PICTURE: &str = "Text in the picture";

/// The page a passage of a PDF is on.
pub fn page_of(chunk: &Chunk) -> Option<u32> {
    chunk
        .heading_path
        .as_deref()?
        .strip_prefix("Page ")?
        .split(" > ")
        .next()?
        .parse()
        .ok()
}

fn tree_sitter_language(summary: &ArtifactSummary) -> Option<Language> {
    Some(match summary.language.as_deref() {
        Some("TypeScript") if summary.path.to_ascii_lowercase().ends_with(".tsx") => {
            tree_sitter_typescript::LANGUAGE_TSX.into()
        }
        Some("TypeScript") | Some("JavaScript") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        Some("Vue" | "Svelte" | "Astro") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        Some("Python") => tree_sitter_python::LANGUAGE.into(),
        Some("Rust") => tree_sitter_rust::LANGUAGE.into(),
        Some("Go") => tree_sitter_go::LANGUAGE.into(),
        Some("Java") => tree_sitter_java::LANGUAGE.into(),
        Some("C#") => tree_sitter_c_sharp::LANGUAGE.into(),
        // The PHP grammar that also reads the HTML around `<?php … ?>` tags.
        Some("PHP") => tree_sitter_php::LANGUAGE_PHP.into(),
        language => return languages::grammar(language?),
    })
}

/// Whether a program wrote the file or squeezed it into long lines, by what it holds (V0.14.70).
fn is_generated(summary: &ArtifactSummary, text: &str) -> bool {
    if !matches!(summary.artifact_type, ArtifactType::CodeFile) {
        return false;
    }
    let start = text.lines().take(10).collect::<Vec<_>>().join("\n");
    let start = start.chars().take(2_000).collect::<String>().to_lowercase();
    let says_so = ["@generated", "code generated by", "<auto-generated", "autogenerated by"];
    let says_so = says_so.iter().any(|words| start.contains(words));
    says_so
        || (start.contains("generated") && start.contains("do not edit"))
        || text.len() > 5_000.max(500 * text.lines().count())
}

/// Adds what the commit that last changed a file says, as a passage of its own (V0.14.72).
pub fn add_commit_message(summary: &ArtifactSummary, output: &mut IndexArtifactOutput, message: &str) {
    let lines = message.lines().map(|text| Line {
        number: 0,
        text: text.to_owned(),
    });
    let next = output.chunks.last().map_or(0, |chunk| chunk.chunk_index + 1);
    if let Some(mut chunk) = build_chunk(summary, next, lines.collect(), Some("Last commit".to_owned())) {
        (chunk.start_line, chunk.end_line) = (None, None);
        output.chunks.push(chunk);
    }
}

/// The scripts of a component, with spaces in place of the rest so that everything keeps its position (V0.14.64).
fn script_of<'a>(summary: &ArtifactSummary, text: &'a str) -> std::borrow::Cow<'a, str> {
    if !matches!(summary.language.as_deref(), Some("Vue" | "Svelte" | "Astro")) {
        return text.into();
    }
    let (mut script, mut inside) = (String::with_capacity(text.len()), false);
    for (row, line) in text.split_inclusive('\n').enumerate() {
        let tag = line.trim_start();
        // The script of an Astro page is between two `---` at its start.
        let fence = tag.trim_end() == "---" && (row == 0 || inside);
        if fence {
            inside = !inside;
        } else if tag.starts_with("<script") {
            inside = !tag.contains("</script>");
        } else if tag.starts_with("</script") {
            inside = false;
        } else if inside {
            script.push_str(line);
            continue;
        }
        let blank = |byte: u8| if byte == b'\n' { '\n' } else { ' ' };
        script.extend(line.bytes().map(blank));
    }
    script.into()
}

fn parse_tree(language: &Language, text: &str) -> Result<Tree> {
    let mut parser = Parser::new();
    parser.set_language(language)?;
    parser
        .parse(text, None)
        .ok_or_else(|| anyhow::anyhow!("parser returned no syntax tree"))
}

fn symbols_from_tree(tree: &Tree, summary: &ArtifactSummary, text: &str) -> Vec<Symbol> {
    let mut symbols = Vec::new();
    collect_symbols(tree.root_node(), summary, text, &mut symbols);
    symbols.sort_by_key(|symbol| (symbol.start_line.unwrap_or(i64::MAX), symbol.name.clone()));
    symbols
}

/// What the comment above a declaration says, or the text a Python function starts with (V0.14.67).
fn documentation(text: &str, row: usize, language: Option<&str>) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let python = language == Some("Python");
    if python {
        let body = lines[row..].iter().position(|line| line.ends_with(':'))? + row + 1;
        let first = lines.get(body)?;
        if let Some(mark) = ["\"\"\"", "'''"].into_iter().find(|mark| first.starts_with(mark)) {
            let rest = lines[body..].join(" ");
            return plain_comment(rest[mark.len()..].split(mark).next()?);
        }
    }
    let mark = match language? {
        "Python" | "Ruby" | "Shell" | "PowerShell" | "Elixir" | "Terraform" | "YAML" | "GraphQL" | "Dockerfile"
        | "Makefile" => "#",
        "SQL" | "Lua" => "--",
        _ => "//",
    };
    // An attribute or a decorator stands between the two.
    let between = |line: &&str| line.starts_with('@') || line.starts_with("#[") || line.starts_with("template");
    let mut above = lines[..row].iter().rev().skip_while(|line| between(line)).peekable();
    let mut said = Vec::new();
    if above.peek()?.ends_with("*/") {
        for line in above.take(60) {
            said.push(line.trim_start_matches(['/', '*']).trim_end_matches(['/', '*']));
            if line.starts_with("/*") {
                break;
            }
        }
    } else {
        let comment = above.take_while(|line| line.starts_with(mark)).take(60);
        said.extend(comment.map(|line| line.trim_start_matches(['/', '#', '-', '!'])));
    }
    said.reverse();
    plain_comment(&said.join(" "))
}

/// A comment as one line of at most 400 characters.
fn plain_comment(text: &str) -> Option<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then(|| text.chars().take(400).collect())
}

fn symbols_from_outline(outline: &[outline::Declared], summary: &ArtifactSummary, text: &str) -> Vec<Symbol> {
    let lines: Vec<&str> = text.lines().collect();
    let ends = outline.iter().skip(1).map(|next| next.row).chain([lines.len()]);
    let symbols = outline.iter().zip(ends).map(|(declared, end)| Symbol {
        id: String::new(),
        artifact_id: summary.id.clone(),
        workspace_id: summary.workspace_id.clone(),
        kind: declared.kind.clone(),
        name: declared.name.clone(),
        signature: Some(
            lines[declared.row]
                .trim()
                .trim_end_matches(['{', '('])
                .trim_end()
                .to_owned(),
        ),
        start_line: Some(declared.row as i64 + 1),
        end_line: Some(end as i64),
        metadata: json!({
            "language": summary.language,
            "source_path": summary.path,
            "documentation": documentation(text, declared.row, summary.language.as_deref()),
        }),
    });
    symbols.collect()
}

/// Walks the tree with a cursor, not by recursion: a file can nest thousands deep, and a stack overflow stops the whole server.
fn collect_symbols(root: Node<'_>, summary: &ArtifactSummary, text: &str, output: &mut Vec<Symbol>) {
    let (mut cursor, mut depth) = (root.walk(), 0);
    loop {
        push_symbols(cursor.node(), summary, text, output);
        if depth < SYMBOL_MAX_DEPTH && cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
            depth -= 1;
        }
    }
}

fn push_symbols(node: Node<'_>, summary: &ArtifactSummary, text: &str, output: &mut Vec<Symbol>) {
    let language = match summary.language.as_deref() {
        Some("Vue" | "Svelte" | "Astro") => Some("TypeScript"),
        language => language,
    };
    let named = symbol_descriptors(node, language).into_iter();
    let named = named.filter_map(|(kind, name)| Some((kind, name.utf8_text(text.as_bytes()).ok()?.trim().to_owned())));
    let named = named.chain(languages::declaration(node, language.unwrap_or_default(), text));
    for (kind, name) in named.filter(|(_, name)| !name.is_empty()) {
        output.push(Symbol {
            id: String::new(),
            artifact_id: summary.id.clone(),
            workspace_id: summary.workspace_id.clone(),
            kind,
            name,
            signature: symbol_signature(node, text),
            start_line: Some(node.start_position().row as i64 + 1),
            end_line: Some(node.end_position().row as i64 + 1),
            metadata: json!({
                "language": summary.language,
                "source_path": summary.path,
                "documentation": documentation(text, node.start_position().row, summary.language.as_deref()),
            }),
        });
    }
}

/// The symbols a node declares: usually one, none for most nodes, and several for `const a, b = 1, 2` or `int x, y;`.
fn symbol_descriptors<'a>(node: Node<'a>, language: Option<&str>) -> Vec<(SymbolKind, Node<'a>)> {
    if let Some(found) = symbol_descriptor(node, language) {
        return vec![found];
    }
    let names_of = |field: &str| {
        let mut cursor = node.walk();
        node.children_by_field_name(field, &mut cursor)
            .filter(|child| child.kind() == "identifier")
            .collect::<Vec<_>>()
    };
    match (language, node.kind()) {
        // Go: constants and variables of the package; those inside a function are not worth finding.
        (Some("Go"), "const_spec") if is_package_level(node) => names_of("name")
            .into_iter()
            .map(|name| (SymbolKind::Constant, name))
            .collect(),
        (Some("Go"), "var_spec") if is_package_level(node) => names_of("name")
            .into_iter()
            .map(|name| (SymbolKind::Variable, name))
            .collect(),
        // Java: the fields of a class, one for each declarator (`int a, b;`).
        (Some("Java"), "field_declaration") => {
            let mut cursor = node.walk();
            node.children_by_field_name("declarator", &mut cursor)
                .filter_map(|declarator| declarator.child_by_field_name("name"))
                .map(|name| (SymbolKind::Field, name))
                .collect()
        }
        // PHP: `$name` of a property is named `name`, and a constant is the first name of its element.
        (Some("PHP"), "property_element") => node
            .child_by_field_name("name")
            .and_then(|variable| first_child_of_kind(variable, "name"))
            .map(|name| vec![(SymbolKind::Property, name)])
            .unwrap_or_default(),
        (Some("PHP"), "const_element") => first_child_of_kind(node, "name")
            .map(|name| vec![(SymbolKind::Constant, name)])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Whether a declaration stands outside every function and method (Go).
fn is_package_level(node: Node<'_>) -> bool {
    !(has_ancestor_kind(node, "function_declaration")
        || has_ancestor_kind(node, "method_declaration")
        || has_ancestor_kind(node, "func_literal"))
}

fn first_child_of_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).find(|child| child.kind() == kind);
    found
}

fn symbol_descriptor<'a>(node: Node<'a>, language: Option<&str>) -> Option<(SymbolKind, Node<'a>)> {
    let name = node.child_by_field_name("name")?;
    let kind = match (language, node.kind()) {
        (Some("TypeScript") | Some("JavaScript"), "function_declaration") => SymbolKind::Function,
        (Some("TypeScript") | Some("JavaScript"), "class_declaration") => SymbolKind::Class,
        (Some("TypeScript") | Some("JavaScript"), "interface_declaration") => SymbolKind::Interface,
        (Some("TypeScript") | Some("JavaScript"), "enum_declaration") => SymbolKind::Enum,
        (Some("TypeScript") | Some("JavaScript"), "method_definition") => SymbolKind::Method,
        (Some("Python"), "function_definition") if has_ancestor_kind(node, "class_definition") => SymbolKind::Method,
        (Some("Python"), "function_definition") => SymbolKind::Function,
        (Some("Python"), "class_definition") => SymbolKind::Class,
        (Some("Rust"), "function_item") if has_ancestor_kind(node, "impl_item") => SymbolKind::Method,
        (Some("Rust"), "function_item") => SymbolKind::Function,
        (Some("Rust"), "enum_item") => SymbolKind::Enum,
        (Some("Rust"), "struct_item") => SymbolKind::Class,
        (Some("Rust"), "trait_item") => SymbolKind::Interface,
        (Some("Go"), "function_declaration") => SymbolKind::Function,
        (Some("Go"), "method_declaration") => SymbolKind::Method,
        // Structs and interfaces are classes and interfaces; any other named type of the package (`type ID int`) and an
        // alias (`type A = B`) are type aliases.
        (Some("Go"), "type_spec") => match node.child_by_field_name("type").map(|node| node.kind()) {
            Some("struct_type") => SymbolKind::Class,
            Some("interface_type") => SymbolKind::Interface,
            _ if is_package_level(node) => SymbolKind::TypeAlias,
            _ => return None,
        },
        (Some("Go"), "type_alias") if is_package_level(node) => SymbolKind::TypeAlias,
        (Some("Java"), "class_declaration" | "record_declaration") => SymbolKind::Class,
        (Some("Java"), "interface_declaration" | "annotation_type_declaration") => SymbolKind::Interface,
        (Some("Java"), "enum_declaration") => SymbolKind::Enum,
        (Some("Java"), "method_declaration" | "constructor_declaration") => SymbolKind::Method,
        (Some("C#"), "class_declaration" | "record_declaration" | "struct_declaration") => SymbolKind::Class,
        (Some("C#"), "interface_declaration") => SymbolKind::Interface,
        (Some("C#"), "enum_declaration") => SymbolKind::Enum,
        (Some("C#"), "method_declaration" | "constructor_declaration") => SymbolKind::Method,
        (Some("C#"), "property_declaration") => SymbolKind::Property,
        (Some("PHP"), "class_declaration") => SymbolKind::Class,
        (Some("PHP"), "interface_declaration" | "trait_declaration") => SymbolKind::Interface,
        (Some("PHP"), "enum_declaration") => SymbolKind::Enum,
        (Some("PHP"), "function_definition") => SymbolKind::Function,
        (Some("PHP"), "method_declaration") => SymbolKind::Method,
        _ => return None,
    };
    Some((kind, name))
}

fn has_ancestor_kind(mut node: Node<'_>, kind: &str) -> bool {
    while let Some(parent) = node.parent() {
        if parent.kind() == kind {
            return true;
        }
        node = parent;
    }
    false
}

/// What is between the braces of a declaration, whether its grammar names it or not.
fn body_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body").or_else(|| {
        let mut cursor = node.walk();
        let children = node.named_children(&mut cursor).collect::<Vec<_>>();
        let is_body = |child: &Node<'_>| child.kind().ends_with("body") || child.kind().ends_with("block");
        children.into_iter().rev().find(is_body)
    })
}

fn symbol_signature(node: Node<'_>, text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let end = body_of(node)
        .map(|body| body.start_byte())
        .unwrap_or_else(|| node.end_byte())
        .min(node.start_byte().saturating_add(400));
    let signature = std::str::from_utf8(bytes.get(node.start_byte()..end)?).ok()?;
    let signature = signature.split_whitespace().collect::<Vec<_>>().join(" ");
    (!signature.is_empty()).then_some(signature)
}

fn chunk_markdown(summary: &ArtifactSummary, text: &str) -> Vec<Chunk> {
    let mut sections = split_markdown_sections(text);
    if sections.is_empty() {
        sections.push(MarkdownSection {
            heading_path: Vec::new(),
            lines: numbered_lines(text),
        });
    }

    let mut chunks = Vec::new();
    let mut next_index = 0_i64;

    for section in sections {
        let heading_path = if section.heading_path.is_empty() {
            None
        } else {
            Some(section.heading_path.join(" > "))
        };

        // A paragraph of a Word file is one line, however long it is.
        let lines = if has_extension(&summary.path, OUTLINED) {
            split_long_lines(section.lines, TEXT_WINDOW_CHARS)
        } else {
            section.lines
        };
        for window in split_section_by_chars(lines, MARKDOWN_TARGET_CHARS) {
            if let Some(chunk) = build_chunk(summary, next_index, window, heading_path.clone()) {
                chunks.push(chunk);
                next_index += 1;
            }
        }
    }

    chunks
}

fn chunk_by_line_windows(summary: &ArtifactSummary, text: &str) -> Vec<Chunk> {
    let lines = split_long_lines(numbered_lines(text), TEXT_WINDOW_CHARS);
    let mut chunks = Vec::new();
    let mut window: Vec<Line> = Vec::new();
    let mut window_chars = 0_usize;
    let mut index = 0_i64;

    for line in lines {
        let line_chars = line.text.chars().count() + 1;
        if !window.is_empty() && (window.len() >= TEXT_WINDOW_LINES || window_chars + line_chars > TEXT_WINDOW_CHARS) {
            if let Some(chunk) = build_chunk(summary, index, std::mem::take(&mut window), None) {
                chunks.push(chunk);
                index += 1;
            }
            window_chars = 0;
        }
        window_chars += line_chars;
        window.push(line);
    }
    if let Some(chunk) = build_chunk(summary, index, window, None) {
        chunks.push(chunk);
    }

    chunks
}

/// The formats read as text with their headings marked as in Markdown.
const OUTLINED: &[&str] = &[
    "docx", "one", "odt", "rtf", "epub", "ipynb", "log", "xml", "htm", "html", "rst", "adoc", "asciidoc", "org", "tex",
    "srt", "vtt", "ics", "vcf", "jsonl", "ndjson", "drawio", "mmd", "puml", "plantuml", "mbox", "pst",
];

/// The most words one passage's identifiers add to the search index.
const MAX_IDENTIFIER_WORDS: usize = 200;

/// The words inside the camel-case names of a passage: `getUserById` gives `get user by id`. Names joined by `_` or `-`
/// need nothing, since the index already reads their parts as words.
fn identifier_words(text: &str) -> Option<String> {
    let mut seen = std::collections::HashSet::new();
    let mut words: Vec<String> = Vec::new();
    for token in text.split(|character: char| !character.is_alphanumeric()) {
        let parts = camel_parts(token);
        if parts.len() < 2 {
            continue;
        }
        for part in parts {
            let word = part.to_lowercase();
            if word.len() > 1 && words.len() < MAX_IDENTIFIER_WORDS && seen.insert(word.clone()) {
                words.push(word);
            }
        }
    }
    (!words.is_empty()).then(|| words.join(" "))
}

/// A name cut where a capital starts a word: `parseHTTPResponse` is `parse`, `HTTP`, `Response`.
fn camel_parts(name: &str) -> Vec<&str> {
    let characters: Vec<(usize, char)> = name.char_indices().collect();
    let mut parts = Vec::new();
    let mut start = 0;
    for index in 1..characters.len() {
        let (at, character) = characters[index];
        let before = characters[index - 1].1;
        let after_is_lower = characters.get(index + 1).is_some_and(|(_, next)| next.is_lowercase());
        if character.is_uppercase()
            && (before.is_lowercase() || before.is_ascii_digit() || (before.is_uppercase() && after_is_lower))
        {
            parts.push(&name[start..at]);
            start = at;
        }
    }
    parts.push(&name[start..]);
    parts
}

fn has_extension(path: &str, extensions: &[&str]) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extensions.iter().any(|wanted| extension.eq_ignore_ascii_case(wanted)))
}

/// Whether a line is where a slide starts in the text a presentation is read as: `Slide 4` or `Slide 4: Roadmap`.
fn is_slide_title(line: &str) -> bool {
    line.strip_prefix("Slide ").is_some_and(|rest| {
        let number = rest.split(':').next().unwrap_or_default();
        !number.is_empty() && number.chars().all(|character| character.is_ascii_digit())
    })
}

/// A presentation's slides, each its title and lines. Nothing when the text does not start with a slide.
fn slide_sections(text: &str) -> Option<Vec<(String, Vec<Line>)>> {
    let mut slides: Vec<(String, Vec<Line>)> = Vec::new();
    let mut after_blank = true;
    for line in numbered_lines(text) {
        let blank = line.text.trim().is_empty();
        if after_blank && is_slide_title(&line.text) {
            slides.push((line.text.clone(), vec![line]));
        } else {
            match slides.last_mut() {
                Some((_, lines)) => lines.push(line),
                None if blank => {}
                None => return None,
            }
        }
        after_blank = blank;
    }
    (!slides.is_empty()).then_some(slides)
}

/// A PDF's pages, each `Page N` and its lines (V0.11.280), parted at the headings, which follow it: `Page 3 > Termination > Notice`
/// (V0.14.27). A line holding only a form feed ends a page.
fn page_sections(text: &str) -> Vec<(String, Vec<Line>)> {
    let mut page = 1;
    let mut sections = vec![("Page 1".to_owned(), Vec::new())];
    let mut headings: Vec<(usize, String)> = Vec::new();
    // Whether the section holds more than headings: a title right above another stays with it.
    let mut has_text = false;
    for line in numbered_lines(text) {
        let ends_page = line.text == "\u{c}";
        let heading = parse_markdown_heading(&line.text);
        page += i64::from(ends_page);
        if let Some((level, title)) = &heading {
            headings.retain(|(above, _)| above < level);
            headings.push((*level, title.clone()));
        }
        if ends_page || heading.is_some() {
            let titles = headings
                .iter()
                .map(|(_, title)| format!(" > {title}"))
                .collect::<String>();
            let place = format!("Page {page}{titles}");
            match sections.last_mut() {
                Some(section) if !ends_page && !has_text => section.0 = place,
                _ => sections.push((place, Vec::new())),
            }
            has_text = false;
        }
        if !ends_page {
            has_text |= heading.is_none() && !line.text.trim().is_empty();
            if let Some((_, lines)) = sections.last_mut() {
                lines.push(line);
            }
        }
    }
    sections
}

/// A mail as its headers, its body and the older messages it repeats: the first blank line ends the headers.
fn mail_sections(text: &str) -> Vec<(String, Vec<Line>)> {
    let mut lines = numbered_lines(text);
    let end = lines
        .iter()
        .position(|line| line.text.trim().is_empty())
        .unwrap_or(lines.len());
    let mut body = lines.split_off(end);
    let quoted = body
        .iter()
        .position(|line| line.text == repomemo_ingestion::QUOTED_MESSAGES)
        .unwrap_or(body.len());
    let quoted = body.split_off(quoted);
    vec![
        ("Headers".to_owned(), lines),
        ("Message".to_owned(), body),
        ("Earlier messages, quoted".to_owned(), quoted),
    ]
}

/// The passages of a document that has places of its own: slides, pages, a mail's parts. None spans two, and each says
/// where it is from (V0.11.279).
fn chunk_located(summary: &ArtifactSummary, sections: Vec<(String, Vec<Line>)>) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    for (title, lines) in sections {
        for window in split_section_by_chars(split_long_lines(lines, TEXT_WINDOW_CHARS), MARKDOWN_TARGET_CHARS) {
            if let Some(mut chunk) = build_chunk(summary, chunks.len() as i64, window, Some(title.clone())) {
                chunk.metadata["locator"] = json!(title.to_lowercase());
                chunks.push(chunk);
            }
        }
    }
    chunks
}

/// A spreadsheet's passages (V0.11.278): rows of one sheet, each passage under the sheet's name and header row, so a
/// figure in row 300 still says what it is.
fn chunk_sheets(summary: &ArtifactSummary, text: &str) -> Vec<Chunk> {
    sheet_passages(text)
        .into_iter()
        .enumerate()
        .filter_map(|(index, (sheet, lines))| build_chunk(summary, index as i64, lines, Some(sheet)))
        .collect()
}

/// The passages of the text a spreadsheet is read as: `Sheet: <name>`, the header, one line a row, a blank line between
/// sheets. Each is the sheet's name and its lines. The name and header above a later passage carry the number of its first
/// row, so the lines a passage cites are its rows' own.
fn sheet_passages(text: &str) -> Vec<(String, Vec<Line>)> {
    let mut passages = Vec::new();
    let mut lines = numbered_lines(text).into_iter().peekable();
    while let Some(title) = lines.next() {
        if title.text.trim().is_empty() {
            continue;
        }
        let name = title.text.strip_prefix("Sheet: ").unwrap_or(&title.text).to_owned();
        let header = lines.next_if(|line| !line.text.trim().is_empty());
        let mut rows = Vec::new();
        while let Some(row) = lines.next_if(|line| !line.text.trim().is_empty()) {
            rows.push(row);
        }
        let mut top = vec![title];
        if let Some(mut header) = header {
            if header.text.chars().count() > SHEET_HEADER_CHARS {
                header.text = header.text.chars().take(SHEET_HEADER_CHARS).collect();
            }
            top.push(header);
        }
        let mut groups: Vec<Vec<Line>> = Vec::new();
        let mut chars = 0;
        for row in split_long_lines(rows, SHEET_TARGET_CHARS) {
            let length = row.text.chars().count() + 1;
            match groups.last_mut() {
                Some(group) if group.len() < SHEET_ROWS && chars + length <= SHEET_TARGET_CHARS => {
                    chars += length;
                    group.push(row);
                }
                _ => {
                    chars = length;
                    groups.push(vec![row]);
                }
            }
        }
        if groups.is_empty() {
            passages.push((name, top));
            continue;
        }
        for (position, rows) in groups.into_iter().enumerate() {
            let first = rows.first().map_or(1, |row| row.number);
            let mut passage: Vec<Line> = top
                .iter()
                .map(|line| Line {
                    number: if position == 0 { line.number } else { first },
                    text: line.text.clone(),
                })
                .collect();
            passage.extend(rows);
            passages.push((name.clone(), passage));
        }
    }
    passages
}

/// Cuts a line longer than `max_chars` into pieces at a space where it can (else at the limit); the pieces keep the line's number.
/// A row of a table is cut only when it is three times that long (V0.14.81).
fn split_long_lines(lines: Vec<Line>, max_chars: usize) -> Vec<Line> {
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        let is_row = line.text.contains(" | ");
        if line.text.chars().count() <= if is_row { max_chars * 3 } else { max_chars } {
            out.push(line);
            continue;
        }
        let mut rest: Vec<char> = line.text.chars().collect();
        while rest.len() > max_chars {
            let window = &rest[..max_chars];
            let cut = window
                .iter()
                .rposition(|character| character.is_whitespace())
                .filter(|position| *position > max_chars / 2)
                .map_or(max_chars, |position| position + 1);
            out.push(Line {
                number: line.number,
                text: rest[..cut].iter().collect(),
            });
            rest.drain(..cut);
        }
        if !rest.is_empty() {
            out.push(Line {
                number: line.number,
                text: rest.into_iter().collect(),
            });
        }
    }
    out
}

/// A run of source rows that belongs to one declaration (or one loose statement).
#[derive(Debug, Clone)]
struct CodeUnit {
    start_row: usize,
    end_row: usize,
    label: Option<String>,
    context: Vec<String>,
    /// Comments and attributes stay attached to the declaration that follows.
    leads_next: bool,
}

#[derive(Debug)]
struct CodeGroup {
    context: Vec<String>,
    labels: Vec<String>,
    start_row: usize,
    end_row: usize,
}

/// Chunks source code along declaration boundaries so a function, class or
/// impl block is not cut in half. Small neighbours are packed together up to
/// `CODE_TARGET_CHARS`, and oversized containers are split along their members.
/// Every chunk records the enclosing scope and declared names in its heading
/// path, which is also searchable. Returns `None` when the tree has nothing to
/// anchor on, so the caller can fall back to plain line windows.
fn chunk_code_by_structure(
    summary: &ArtifactSummary,
    text: &str,
    tree: Option<&Tree>,
    outline: &[outline::Declared],
) -> Option<Vec<Chunk>> {
    let lines = numbered_lines(text);
    if lines.is_empty() {
        return None;
    }

    let mut units = Vec::new();
    let language = summary.language.as_deref().unwrap_or_default();
    if let Some(tree) = tree {
        collect_code_units(tree.root_node(), (language, text), &[], 0, &mut units);
    }
    units.extend(outline.iter().map(|declared| CodeUnit {
        start_row: declared.row,
        end_row: declared.row,
        label: Some(declared.name.clone()),
        context: Vec::new(),
        leads_next: false,
    }));
    if units.is_empty() {
        return None;
    }
    let units = merge_leading_comments(close_unit_gaps(units, lines.len()));

    let mut chunks = Vec::new();
    let mut next_index = 0_i64;
    for group in pack_code_units(&units, &lines) {
        let heading_path = code_heading(&group.context, &group.labels);
        let rows = lines[group.start_row..=group.end_row].to_vec();
        let rows_chars: usize = rows.iter().map(|line| line.text.chars().count() + 1).sum();
        let windows = if rows_chars > CODE_SPLIT_CHARS {
            // A single declaration with no structure left to split on.
            split_section_by_chars(split_long_lines(rows, CODE_TARGET_CHARS), CODE_TARGET_CHARS)
        } else {
            vec![rows]
        };
        for window in windows {
            if let Some(chunk) = build_chunk(summary, next_index, window, heading_path.clone()) {
                chunks.push(chunk);
                next_index += 1;
            }
        }
    }

    (!chunks.is_empty()).then_some(chunks)
}

/// `source` is the language and the text.
fn collect_code_units(
    container: Node<'_>,
    source: (&str, &str),
    context: &[String],
    depth: usize,
    out: &mut Vec<CodeUnit>,
) {
    // The next one last. Guards are opened here and not by recursion, as a file can nest thousands of them.
    let mut pending = last_child_first(container);
    while let Some(child) = pending.pop() {
        // The guard of a header is around all it declares, and so is the body of a Terraform or PowerShell file.
        let around_all = depth == 0 && matches!(child.kind(), "body" | "statement_list");
        if around_all || child.kind().starts_with("preproc_if") {
            pending.extend(last_child_first(child));
            continue;
        }
        let target = declaration_target(child);
        let label = unit_label(target, source.1);
        // The first word of a command names nothing.
        let label = label.filter(|_| !matches!(target.kind(), "command" | "preproc_def"));
        // Some grammars put a declaration in a node of its own.
        let named = [Some(target), target.named_child(0)].into_iter().flatten();
        let named = named
            .filter_map(|node| languages::declaration(node, source.0, source.1))
            .next();
        let label = named.map_or(label, |(_, name)| Some(name));
        let start_row = child.start_position().row;
        let end_row = child.end_position().row;
        let leads_next = child.kind().contains("comment") || child.kind() == "attribute_item";
        let size = child.end_byte().saturating_sub(child.start_byte());

        if size > CODE_SPLIT_CHARS && depth < CODE_MAX_NESTING {
            if let Some(body) = body_of(target) {
                let first_member_row = body
                    .named_child(0)
                    .map(|member| member.start_position().row)
                    .unwrap_or(start_row);
                // A body of one member is worth splitting only when that member is itself large:
                // a namespace holding one big class.
                let members = body.named_child_count();
                let only_member_is_large = members == 1
                    && body
                        .named_child(0)
                        .is_some_and(|member| member.end_byte().saturating_sub(member.start_byte()) > CODE_SPLIT_CHARS);
                if (members > 1 || only_member_is_large) && first_member_row > start_row {
                    let header_index = out.len();
                    out.push(CodeUnit {
                        start_row,
                        end_row: first_member_row - 1,
                        label: label.clone(),
                        context: context.to_vec(),
                        leads_next: false,
                    });
                    let mut inner_context = context.to_vec();
                    inner_context.push(label.clone().unwrap_or_else(|| target.kind().to_owned()));
                    collect_code_units(body, source, &inner_context, depth + 1, out);
                    if out.len() > header_index + 1 {
                        // Closing braces belong to the last member.
                        if let Some(last) = out.last_mut() {
                            last.end_row = last.end_row.max(end_row);
                        }
                        continue;
                    }
                    // Nothing to split on after all: drop the header and keep it whole.
                    out.truncate(header_index);
                }
            }
        }

        out.push(CodeUnit {
            start_row,
            end_row,
            label,
            context: context.to_vec(),
            leads_next,
        });
    }
}

fn last_child_first(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    let mut children = node.named_children(&mut cursor).collect::<Vec<_>>();
    children.reverse();
    children
}

/// Looks through wrappers such as `export` and Python decorators to the
/// declaration that carries the name and body.
fn declaration_target(node: Node<'_>) -> Node<'_> {
    match node.kind() {
        "export_statement" => node.child_by_field_name("declaration").unwrap_or(node),
        "template_declaration" => node
            .named_child(node.named_child_count().saturating_sub(1))
            .unwrap_or(node),
        "decorated_definition" => node.child_by_field_name("definition").unwrap_or(node),
        // Go: `type Store struct {…}` is a declaration holding one `type_spec`.
        "type_declaration" => {
            let mut cursor = node.walk();
            let specs = node
                .named_children(&mut cursor)
                .filter(|child| child.kind() == "type_spec")
                .collect::<Vec<_>>();
            if specs.len() == 1 {
                specs[0]
            } else {
                node
            }
        }
        _ => node,
    }
}

fn unit_label(node: Node<'_>, text: &str) -> Option<String> {
    let read = |node: Node<'_>| {
        node.utf8_text(text.as_bytes()).ok().map(|value| {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            value.chars().take(80).collect::<String>()
        })
    };
    match node.kind() {
        "impl_item" => {
            let type_name = read(node.child_by_field_name("type")?)?;
            Some(match node.child_by_field_name("trait").and_then(read) {
                Some(trait_name) => format!("impl {trait_name} for {type_name}"),
                None => format!("impl {type_name}"),
            })
        }
        // Go methods are named after their receiver: `Store.Get`.
        "method_declaration" => {
            let name = read(node.child_by_field_name("name")?)?;
            let receiver = node
                .child_by_field_name("receiver")
                .and_then(|receiver| receiver_type_name(receiver, text));
            Some(match receiver {
                Some(receiver) => format!("{receiver}.{name}"),
                None => name,
            })
        }
        "lexical_declaration" | "variable_declaration" => {
            let mut cursor = node.walk();
            let declarator = node
                .named_children(&mut cursor)
                .find(|child| child.kind() == "variable_declarator")?;
            // Destructuring patterns such as `const [a, setA] = useState()` are not names.
            let name = declarator.child_by_field_name("name")?;
            (name.kind() == "identifier").then(|| read(name)).flatten()
        }
        _ => read(node.child_by_field_name("name")?),
    }
}

/// The type a Go method belongs to: `(s *Store)` gives `Store`.
fn receiver_type_name(receiver: Node<'_>, text: &str) -> Option<String> {
    let mut cursor = receiver.walk();
    let parameter = receiver
        .named_children(&mut cursor)
        .find(|child| child.kind() == "parameter_declaration")?;
    let written = parameter.child_by_field_name("type")?.utf8_text(text.as_bytes()).ok()?;
    let name = written
        .trim_start_matches('*')
        .split('[')
        .next()
        .unwrap_or_default()
        .trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Makes the units cover every row exactly once: blank lines and gaps join the
/// following unit, and trailing rows join the last one. Units that share rows
/// with their predecessor (several declarations on one line) are folded in.
fn close_unit_gaps(units: Vec<CodeUnit>, total_rows: usize) -> Vec<CodeUnit> {
    let mut closed: Vec<CodeUnit> = Vec::with_capacity(units.len());
    for mut unit in units {
        let next_start = closed.last().map_or(0, |previous| previous.end_row + 1);
        if unit.end_row < next_start {
            if let Some(previous) = closed.last_mut() {
                previous.label = match (previous.label.take(), unit.label) {
                    (Some(first), Some(second)) => Some(format!("{first}, {second}")),
                    (first, second) => first.or(second),
                };
            }
            continue;
        }
        unit.start_row = next_start;
        closed.push(unit);
    }
    if let Some(last) = closed.last_mut() {
        last.end_row = total_rows.saturating_sub(1);
    }
    closed
}

fn merge_leading_comments(units: Vec<CodeUnit>) -> Vec<CodeUnit> {
    let mut merged: Vec<CodeUnit> = Vec::with_capacity(units.len());
    let mut leading: Option<CodeUnit> = None;
    for unit in units {
        let unit = match leading.take() {
            Some(lead) if lead.context == unit.context => CodeUnit {
                start_row: lead.start_row,
                ..unit
            },
            Some(lead) => {
                merged.push(lead);
                unit
            }
            None => unit,
        };
        if unit.leads_next {
            leading = Some(unit);
        } else {
            merged.push(unit);
        }
    }
    merged.extend(leading);
    merged
}

fn pack_code_units(units: &[CodeUnit], lines: &[Line]) -> Vec<CodeGroup> {
    let row_chars = |unit: &CodeUnit| -> usize {
        lines[unit.start_row..=unit.end_row]
            .iter()
            .map(|line| line.text.chars().count() + 1)
            .sum()
    };

    let mut groups: Vec<CodeGroup> = Vec::new();
    let mut current_chars = 0_usize;
    for unit in units {
        let unit_chars = row_chars(unit);
        match groups.last_mut() {
            Some(group) if group.context == unit.context && current_chars + unit_chars <= CODE_TARGET_CHARS => {
                group.end_row = unit.end_row;
                group.labels.extend(unit.label.clone());
                current_chars += unit_chars;
            }
            _ => {
                groups.push(CodeGroup {
                    context: unit.context.clone(),
                    labels: unit.label.iter().cloned().collect(),
                    start_row: unit.start_row,
                    end_row: unit.end_row,
                });
                current_chars = unit_chars;
            }
        }
    }
    groups
}

fn code_heading(context: &[String], labels: &[String]) -> Option<String> {
    let mut parts = context.to_vec();
    if !labels.is_empty() {
        let mut declared = labels.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
        if labels.len() > 4 {
            declared.push_str(", …");
        }
        parts.push(declared);
    }
    (!parts.is_empty()).then(|| parts.join(" > "))
}

fn split_markdown_sections(text: &str) -> Vec<MarkdownSection> {
    let mut sections = Vec::new();
    let mut heading_stack: Vec<(usize, String)> = Vec::new();
    let mut current = MarkdownSection {
        heading_path: Vec::new(),
        lines: Vec::new(),
    };

    // A comment of the code between fences is no heading (V0.14.47).
    let mut in_code = false;
    for line in numbered_lines(text) {
        in_code ^= line.text.trim_start().starts_with("```");
        if let Some((level, heading)) = parse_markdown_heading(&line.text).filter(|_| !in_code) {
            if !current.lines.is_empty() {
                sections.push(current);
            }

            heading_stack.retain(|(existing_level, _)| *existing_level < level);
            heading_stack.push((level, heading));

            current = MarkdownSection {
                heading_path: heading_stack.iter().map(|(_, heading)| heading.clone()).collect(),
                lines: vec![line],
            };
        } else {
            current.lines.push(line);
        }
    }

    if !current.lines.is_empty() {
        sections.push(current);
    }

    sections
}

fn parse_markdown_heading(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|character| *character == '#').count();

    if level == 0 || level > 6 {
        return None;
    }

    let rest = trimmed.get(level..)?;
    if !rest.starts_with(' ') {
        return None;
    }

    let heading = rest.trim().trim_matches('#').trim();
    if heading.is_empty() {
        return None;
    }

    Some((level, heading.to_owned()))
}

/// Where the item of a list starts that the last of these lines goes on with, when the passage before it stays long enough.
fn start_of_item(lines: &[Line], next: &str) -> Option<usize> {
    let goes_on = next.starts_with([' ', '\t']) && !is_item(next);
    let start = lines.iter().rposition(|line| {
        !line.text.trim().is_empty() && (!line.text.starts_with([' ', '\t']) || is_item(&line.text))
    })?;
    (goes_on && start > lines.len() / 2 && is_item(&lines[start].text)).then_some(start)
}

/// `- one`, `* one`, `+ one`, `1. one` or `1) one`.
fn is_item(line: &str) -> bool {
    let line = line.trim_start();
    let number = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    ["- ", "* ", "+ "].iter().any(|mark| line.starts_with(mark))
        || (number.len() < line.len() && (number.starts_with(". ") || number.starts_with(") ")))
}

/// Lines in passages of about this many characters, cut before an item of a list and not inside it (V0.14.81). A table that goes on in the next passage takes its first row, the header, with
/// it (V0.14.30), unless that is as long as a passage's text.
fn split_section_by_chars(lines: Vec<Line>, target_chars: usize) -> Vec<Vec<Line>> {
    let mut windows = Vec::new();
    let mut current = Vec::new();
    let mut current_chars = 0_usize;
    let mut header: Option<String> = None;

    for line in lines {
        let line_chars = line.text.chars().count() + 1;
        let in_table = line.text.contains(" | ");
        if !in_table {
            header = None;
        }
        if !current.is_empty() && current_chars + line_chars > target_chars {
            let rest = start_of_item(&current, &line.text).map(|start| current.split_off(start));
            windows.push(current);
            current = rest.unwrap_or_default();
            current_chars = current.iter().map(|line: &Line| line.text.chars().count() + 1).sum();
            if let Some(header) = header
                .as_ref()
                .filter(|header| header.chars().count() <= SHEET_HEADER_CHARS)
            {
                current_chars = header.chars().count() + 1;
                current.push(Line {
                    number: line.number,
                    text: header.clone(),
                });
            }
        }
        if in_table && header.is_none() {
            header = Some(line.text.clone());
        }

        current_chars += line_chars;
        current.push(line);
    }

    if !current.is_empty() {
        windows.push(current);
    }

    windows
}

fn numbered_lines(text: &str) -> Vec<Line> {
    text.lines()
        .enumerate()
        .map(|(index, line)| Line {
            number: index as i64 + 1,
            text: line.to_owned(),
        })
        .collect()
}

fn build_chunk(
    summary: &ArtifactSummary,
    chunk_index: i64,
    lines: Vec<Line>,
    heading_path: Option<String>,
) -> Option<Chunk> {
    let start_line = lines.first()?.number;
    let end_line = lines.last()?.number;
    let text = lines.into_iter().map(|line| line.text).collect::<Vec<_>>().join("\n");

    if text.trim().is_empty() {
        return None;
    }

    Some(Chunk {
        id: String::new(),
        artifact_id: summary.id.clone(),
        workspace_id: summary.workspace_id.clone(),
        chunk_index,
        token_count: Some(estimate_tokens(&text)),
        start_line: Some(start_line),
        end_line: Some(end_line),
        heading_path,
        content_hash: content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: json!({
            "source_path": summary.path,
            "language": summary.language,
            "artifact_type": summary.artifact_type
        }),
        text,
    })
}

fn estimate_tokens(text: &str) -> i64 {
    let words = text.split_whitespace().count();
    words.max(1) as i64
}

fn content_hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camel_case_names_give_their_words() {
        assert_eq!(camel_parts("parseHTTPResponse"), ["parse", "HTTP", "Response"]);
        assert_eq!(
            identifier_words("let user = getUserById(id); // PaymentService").as_deref(),
            Some("get user by id payment service")
        );
        assert_eq!(identifier_words("plain words and snake_case_names"), None);
    }

    #[test]
    fn pages_and_a_mails_parts_are_sections_of_their_own() {
        let pages = page_sections("One\n\u{c}\n\n\u{c}\nThree");
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[2].0, "Page 3");
        assert_eq!(pages[2].1[0].text, "Three");
        assert_eq!(pages[2].1[0].number, 5);

        let mail = mail_sections("Subject: Hi\nFrom: a@example.com\n\nHello.");
        assert_eq!(mail[0].1.len(), 2);
        assert_eq!(mail[1].1.last().unwrap().text, "Hello.");
    }

    #[test]
    fn a_passage_never_spans_two_slides() {
        let slides = slide_sections("Slide 1: Plan\nShip it\n\nSlide 2\nSlide 3 is next week\nRisks").unwrap();
        let titles: Vec<&str> = slides.iter().map(|(title, _)| title.as_str()).collect();
        assert_eq!(
            titles,
            ["Slide 1: Plan", "Slide 2"],
            "a line about a slide does not start one"
        );
        assert_eq!(slides[1].1.len(), 3);
        assert!(slide_sections("Plain text of an old file").is_none());
    }

    #[test]
    fn every_passage_of_a_sheet_repeats_its_name_and_header_and_cites_its_own_rows() {
        let mut text = "Sheet: Sales\nRegion | Total\n".to_owned();
        for row in 1..=100 {
            text.push_str(&format!("Region: r{row}; Total: {row}\n"));
        }
        text.push_str("\nSheet: Notes\nNote");
        let passages = sheet_passages(&text);
        assert_eq!(passages.len(), 4);
        for (name, lines) in &passages[..3] {
            assert_eq!(name, "Sales");
            assert_eq!(lines[0].text, "Sheet: Sales");
            assert_eq!(lines[1].text, "Region | Total");
            assert!(lines.len() <= SHEET_ROWS + 2);
        }
        // The first starts at the sheet's name, the second at its own first row (line 43).
        assert_eq!(passages[0].1[0].number, 1);
        assert_eq!(passages[1].1[0].number, 43);
        assert_eq!(passages[1].1.last().unwrap().number, 82);
        assert_eq!(passages[3].0, "Notes");
        assert_eq!(passages[3].1.len(), 2);
    }
    use repomemo_domain::ArtifactType;

    #[test]
    fn markdown_chunks_preserve_heading_paths_and_lines() {
        let summary = artifact_summary(ArtifactType::MarkdownDoc, Some("Markdown"));
        let text = "# Intro\nhello\n\n## Setup\none\ntwo\n";

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 2);
        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("Intro"));
        assert_eq!(output.chunks[0].start_line, Some(1));
        assert_eq!(output.chunks[0].end_line, Some(3));
        assert_eq!(output.chunks[1].heading_path.as_deref(), Some("Intro > Setup"));
        assert_eq!(output.chunks[1].start_line, Some(4));
    }

    #[test]
    fn unsupported_languages_use_line_windows() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("TOML"));
        let text = (1..=205)
            .map(|index| format!("def line{index}; end"))
            .collect::<Vec<_>>()
            .join("\n");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 3);
        assert_eq!(output.chunks[0].start_line, Some(1));
        assert_eq!(output.chunks[0].end_line, Some(100));
        assert_eq!(output.chunks[2].start_line, Some(201));
        assert_eq!(output.chunks[2].end_line, Some(205));
    }

    #[test]
    fn a_long_line_is_cut_at_a_space_with_and_without_a_grammar() {
        for language in ["TOML", "Ruby"] {
            let summary = artifact_summary(ArtifactType::CodeFile, Some(language));
            let text = format!("first\n{}\nlast", "word ".repeat(2_000));

            let output = index_artifact(&summary, text.as_bytes()).unwrap();

            assert!(output.chunks.len() >= 5, "{language}");
            assert!(output.chunks.iter().all(|chunk| chunk.text.chars().count() <= 2_000));
            assert_eq!(output.chunks.last().unwrap().end_line, Some(3));
            let kept: usize = output
                .chunks
                .iter()
                .map(|chunk| chunk.text.matches("word").count())
                .sum();
            assert_eq!(kept, 2_000, "{language}");
        }
    }

    #[test]
    fn a_file_that_nests_thousands_deep_is_indexed() {
        for (language, text) in [
            ("Ruby", format!("def lift\nend\n{}1\n", "a = ".repeat(20_000))),
            ("C", format!("int lift(void);\n{}", "#ifdef A\n".repeat(20_000))),
            (
                "TypeScript",
                format!("function lift() {{}}\nconst a = {}", "[".repeat(20_000)),
            ),
            ("Python", format!("def lift():\n    pass\na = {}", "(".repeat(20_000))),
        ] {
            let summary = artifact_summary(ArtifactType::CodeFile, Some(language));
            let output = index_artifact(&summary, text.as_bytes()).unwrap();
            assert!(!output.chunks.is_empty(), "{language}");
            assert_eq!(output.symbols[0].name, "lift", "{language}");
        }
    }

    #[test]
    fn small_declarations_are_packed_and_named() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Rust"));
        let text = "use std::fmt;\n\n/// Adds.\nfn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n";

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 1);
        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("add, sub"));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn large_impl_blocks_are_split_by_method_with_scope_in_the_heading() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Rust"));
        let padding = "        let _padding = \"........................................\";\n".repeat(8);
        let methods = (1..=12)
            .map(|index| {
                format!(
                    "    /// Method {index}.\n    fn method_{index}(&self) -> usize {{\n{padding}        {index}\n    }}\n"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!("struct Store;\n\nimpl Store {{\n{methods}}}\n");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks.len() > 3);
        assert!(output.chunks.iter().skip(1).all(|chunk| chunk
            .heading_path
            .as_deref()
            .unwrap()
            .starts_with("impl Store")));
        // No method is cut in half: every chunk that opens a method also closes it.
        for chunk in &output.chunks {
            let opens = chunk.text.matches("fn method_").count();
            let closes = chunk.text.matches("\n    }").count();
            assert!(closes >= opens, "chunk cut a method: {}", chunk.text);
        }
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn python_decorators_and_class_methods_keep_their_scope() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Python"));
        let body = "        value = 1\n".repeat(200);
        let text = format!(
            "import os\n\n@cache\ndef first():\n    return 1\n\nclass Index:\n    def one(self):\n{body}\n    def two(self):\n{body}"
        );

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks[0].heading_path.as_deref().unwrap().contains("first"));
        assert!(output.chunks.iter().any(|chunk| chunk
            .heading_path
            .as_deref()
            .is_some_and(|path| path.starts_with("Index > one"))));
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn typescript_exports_and_arrow_functions_are_named() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("TypeScript"));
        let text = "export function createStore() {\n  return new Map();\n}\n\nexport const readStore = () => {\n  return 1;\n};\n";

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("createStore, readStore"));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn identical_code_produces_identical_chunk_hashes() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Rust"));
        let text = "fn stable() {}\n";
        let first = index_artifact(&summary, text.as_bytes()).unwrap();
        let second = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(first.chunks[0].content_hash, second.chunks[0].content_hash);
    }

    #[test]
    fn empty_files_produce_no_chunks() {
        let summary = artifact_summary(ArtifactType::File, Some("Text"));
        let output = index_artifact(&summary, b"  \n\n").unwrap();

        assert!(output.chunks.is_empty());
    }

    #[test]
    fn images_are_not_lossily_decoded_into_line_chunks() {
        let summary = artifact_summary(ArtifactType::Image, None);
        let output = index_artifact(&summary, &[0x89, b'P', b'N', b'G', 0, 1]).unwrap();

        assert_eq!(output.chunks.len(), 1, "its name and path only");
        assert_eq!(output.chunks[0].metadata["representation"], "image_metadata");
        assert_eq!(output.warnings.len(), 1);
    }

    #[test]
    fn a_scan_read_by_a_model_keeps_its_pages() {
        let summary = artifact_summary(ArtifactType::File, None);
        let output = index_scan(&summary, "[page]\nRental contract\n[page]\nSigned in Oran");

        let pages = output.chunks.iter().map(|chunk| chunk.heading_path.as_deref());
        assert_eq!(pages.collect::<Vec<_>>(), [Some("Page 1"), Some("Page 2")]);
        assert!(output.chunks[1].text.contains("Oran"));
        assert!(index_scan(&summary, " ").chunks.is_empty());
    }

    #[test]
    fn a_recognized_page_stands_between_the_others() {
        let summary = artifact_summary(ArtifactType::File, None);
        let mut output = index_scan(&summary, "[page]\nCover\n[page]\n[page]\nEnd");
        let read = repomemo_ingestion::RecognizedText {
            text: "Loyer payé d'avance".to_owned(),
            confidence: 88,
        };
        add_recognized_pages(&summary, &mut output, &[(2, read)]);

        let pages: Vec<_> = output
            .chunks
            .iter()
            .map(|chunk| (chunk.chunk_index, page_of(chunk)))
            .collect();
        assert_eq!(pages, [(0, Some(1)), (1, Some(2)), (2, Some(3))]);
        assert_eq!(output.chunks[1].metadata["representation"], "recognized_text");
        assert_eq!(output.chunks[1].metadata["confidence"], 88);
        assert_eq!(output.chunks[1].start_line, None);
    }

    #[test]
    fn visual_description_is_a_single_non_line_chunk() {
        let summary = artifact_summary(ArtifactType::Image, None);
        let output = index_image_description(&summary, "A login screen with an email field.");

        assert_eq!(output.chunks.len(), 1);
        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("Visual description"));
        assert_eq!(output.chunks[0].start_line, None);
        assert_eq!(output.chunks[0].metadata["representation"], "visual_description");
    }

    #[test]
    fn typescript_symbols_include_functions_classes_interfaces_and_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("TypeScript"));
        let text = "interface Store { read(): string }\nclass MemoryStore { read(): string { return 'ok' } }\nfunction createStore(): Store { return new MemoryStore() }";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Store", SymbolKind::Interface, 1));
        assert!(has_symbol(&output, "MemoryStore", SymbolKind::Class, 2));
        assert!(has_symbol(&output, "read", SymbolKind::Method, 2));
        assert!(has_symbol(&output, "createStore", SymbolKind::Function, 3));
    }

    #[test]
    fn python_symbols_distinguish_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Python"));
        let text = "class Index:\n    def search(self, query):\n        return query\n\ndef build_index():\n    return Index()\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Index", SymbolKind::Class, 1));
        assert!(has_symbol(&output, "search", SymbolKind::Method, 2));
        assert!(has_symbol(&output, "build_index", SymbolKind::Function, 5));
    }

    #[test]
    fn rust_symbols_include_enums_functions_and_impl_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Rust"));
        let text =
            "enum State { Ready }\nstruct Index;\nimpl Index { fn search(&self) {} }\nfn build() -> Index { Index }\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "State", SymbolKind::Enum, 1));
        assert!(has_symbol(&output, "Index", SymbolKind::Class, 2));
        assert!(has_symbol(&output, "search", SymbolKind::Method, 3));
        assert!(has_symbol(&output, "build", SymbolKind::Function, 4));
    }

    #[test]
    fn go_symbols_include_structs_interfaces_functions_and_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Go"));
        let text = "package store\n\ntype Store struct{}\n\ntype Reader interface {\n\tRead() string\n}\n\ntype ID int\n\nfunc New() *Store { return &Store{} }\n\nfunc (s *Store) Get(key string) string { return key }\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Store", SymbolKind::Class, 3));
        assert!(has_symbol(&output, "Reader", SymbolKind::Interface, 5));
        assert!(has_symbol(&output, "New", SymbolKind::Function, 11));
        assert!(has_symbol(&output, "Get", SymbolKind::Method, 13));
        // A named type that is neither is a type alias (V0.3.17).
        assert!(has_symbol(&output, "ID", SymbolKind::TypeAlias, 9));
    }

    #[test]
    fn go_constants_variables_and_type_aliases_are_symbols_but_locals_are_not() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Go"));
        let text = "package store\n\nconst MaxItems = 10\n\nconst (\n\tRead, Write = 1, 2\n\tAdmin       = 3\n)\n\nvar Default = New()\n\nvar (\n\tcache map[string]int\n)\n\ntype Handler func(string) error\n\ntype Old = Handler\n\ntype Store struct{}\n\nfunc New() *Store {\n\tconst local = 1\n\tvar scratch int\n\ttype inner int\n\t_ = local + scratch\n\treturn &Store{}\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "MaxItems", SymbolKind::Constant, 3));
        assert!(has_symbol(&output, "Read", SymbolKind::Constant, 6));
        assert!(has_symbol(&output, "Write", SymbolKind::Constant, 6));
        assert!(has_symbol(&output, "Admin", SymbolKind::Constant, 7));
        assert!(has_symbol(&output, "Default", SymbolKind::Variable, 10));
        assert!(has_symbol(&output, "cache", SymbolKind::Variable, 13));
        assert!(has_symbol(&output, "Handler", SymbolKind::TypeAlias, 16));
        assert!(has_symbol(&output, "Old", SymbolKind::TypeAlias, 18));
        assert!(has_symbol(&output, "Store", SymbolKind::Class, 20));
        assert!(has_symbol(&output, "New", SymbolKind::Function, 22));
        // Inside a function: no constant, no variable and no type that is neither a struct nor an interface.
        assert!(output
            .symbols
            .iter()
            .all(|symbol| !matches!(symbol.name.as_str(), "local" | "scratch" | "inner")));
    }

    #[test]
    fn java_fields_are_symbols_one_for_each_name() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Java"));
        let text = "package app;\n\npublic class Config {\n    private static final int LIMIT = 5;\n    private String name, label;\n    int[] sizes;\n\n    public String name() {\n        int local = 1;\n        return name;\n    }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Config", SymbolKind::Class, 3));
        assert!(has_symbol(&output, "LIMIT", SymbolKind::Field, 4));
        assert!(has_symbol(&output, "name", SymbolKind::Field, 5));
        assert!(has_symbol(&output, "label", SymbolKind::Field, 5));
        assert!(has_symbol(&output, "sizes", SymbolKind::Field, 6));
        assert!(has_symbol(&output, "name", SymbolKind::Method, 8));
        assert!(
            output.symbols.iter().all(|symbol| symbol.name != "local"),
            "a local variable is not a field"
        );
    }

    #[test]
    fn csharp_properties_are_symbols() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("C#"));
        let text = "namespace App;\n\npublic class Account\n{\n    public string Owner { get; set; }\n    public int Balance => 3;\n    private int cached;\n\n    public void Close()\n    {\n        var temp = 1;\n    }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Account", SymbolKind::Class, 3));
        assert!(has_symbol(&output, "Owner", SymbolKind::Property, 5));
        assert!(has_symbol(&output, "Balance", SymbolKind::Property, 6));
        assert!(has_symbol(&output, "Close", SymbolKind::Method, 9));
        assert!(output.symbols.iter().all(|symbol| symbol.name != "temp"));
    }

    #[test]
    fn php_properties_and_constants_are_symbols_without_the_dollar_sign() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("PHP"));
        let text = "<?php\nconst VERSION = '1';\n\nclass Account\n{\n    const LIMIT = 5;\n    public $owner;\n    private static int $count = 0, $total = 1;\n\n    public function close() {\n        $local = 1;\n    }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "VERSION", SymbolKind::Constant, 2));
        assert!(has_symbol(&output, "Account", SymbolKind::Class, 4));
        assert!(has_symbol(&output, "LIMIT", SymbolKind::Constant, 6));
        assert!(has_symbol(&output, "owner", SymbolKind::Property, 7));
        assert!(has_symbol(&output, "count", SymbolKind::Property, 8));
        assert!(has_symbol(&output, "total", SymbolKind::Property, 8));
        assert!(has_symbol(&output, "close", SymbolKind::Method, 10));
        assert!(output
            .symbols
            .iter()
            .all(|symbol| !symbol.name.starts_with('$') && symbol.name != "local"));
    }

    #[test]
    fn go_declarations_are_packed_and_methods_named_after_their_type() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Go"));
        let text = "package store\n\n// Store keeps values.\ntype Store struct{}\n\n// Get reads one.\nfunc (s *Store) Get(key string) string {\n\treturn key\n}\n\nfunc New() *Store {\n\treturn &Store{}\n}\n";

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 1);
        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("Store, Store.Get, New"));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn go_files_split_between_functions_not_inside_them() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Go"));
        let padding = "\tvalue := \"....................................\"\n".repeat(20);
        let functions = (1..=10)
            .map(|index| format!("func step{index}() int {{\n{padding}\treturn {index}\n}}\n"))
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!("package steps\n\n{functions}");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks.len() > 3);
        for chunk in &output.chunks {
            let opens = chunk.text.matches("func step").count();
            let closes = chunk.text.matches("\n}").count();
            assert!(closes >= opens, "chunk cut a function: {}", chunk.text);
        }
        assert!(output
            .chunks
            .iter()
            .any(|chunk| chunk.heading_path.as_deref().is_some_and(|path| path.contains("step1"))));
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn java_symbols_include_classes_interfaces_enums_records_and_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Java"));
        let text = "package app;\n\npublic interface Reader { String read(); }\n\nenum State { READY }\n\nrecord Point(int x, int y) {}\n\npublic class Store implements Reader {\n    public Store() {}\n    public String read() { return \"ok\"; }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Reader", SymbolKind::Interface, 3));
        assert!(has_symbol(&output, "State", SymbolKind::Enum, 5));
        assert!(has_symbol(&output, "Point", SymbolKind::Class, 7));
        assert!(has_symbol(&output, "Store", SymbolKind::Class, 9));
        assert!(has_symbol(&output, "Store", SymbolKind::Method, 10));
        assert!(has_symbol(&output, "read", SymbolKind::Method, 11));
    }

    #[test]
    fn large_java_classes_are_split_by_method_with_the_class_in_the_heading() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("Java"));
        let padding = "        String padding = \"........................................\";\n".repeat(8);
        let methods = (1..=12)
            .map(|index| {
                format!(
                    "    /** Method {index}. */\n    public int method{index}() {{\n{padding}        return {index};\n    }}\n"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!("package app;\n\npublic class Store {{\n{methods}}}\n");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks.len() > 3);
        assert!(output
            .chunks
            .iter()
            .skip(1)
            .all(|chunk| chunk.heading_path.as_deref().unwrap().starts_with("Store")));
        for chunk in &output.chunks {
            let opens = chunk.text.matches("public int method").count();
            let closes = chunk.text.matches("\n    }").count();
            assert!(closes >= opens, "chunk cut a method: {}", chunk.text);
        }
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn csharp_symbols_include_types_enums_methods_and_constructors() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("C#"));
        let text = "using System;\n\nnamespace App;\n\npublic interface IReader { string Read(); }\n\npublic enum State { Ready }\n\npublic struct Point { public int X; }\n\npublic class Store : IReader\n{\n    public Store() { }\n    public string Read() { return \"ok\"; }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "IReader", SymbolKind::Interface, 5));
        assert!(has_symbol(&output, "State", SymbolKind::Enum, 7));
        assert!(has_symbol(&output, "Point", SymbolKind::Class, 9));
        assert!(has_symbol(&output, "Store", SymbolKind::Class, 11));
        assert!(has_symbol(&output, "Store", SymbolKind::Method, 13));
        assert!(has_symbol(&output, "Read", SymbolKind::Method, 14));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn large_csharp_classes_inside_a_namespace_are_split_by_method() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("C#"));
        let padding = "            var padding = \"........................................\";\n".repeat(8);
        let methods = (1..=12)
            .map(|index| {
                format!(
                    "        /// <summary>Method {index}.</summary>\n        public int Method{index}()\n        {{\n{padding}            return {index};\n        }}\n"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!("namespace App\n{{\n    public class Store\n    {{\n{methods}    }}\n}}\n");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks.len() > 3);
        assert!(output.chunks.iter().skip(1).all(|chunk| chunk
            .heading_path
            .as_deref()
            .unwrap()
            .starts_with("App > Store")));
        for chunk in &output.chunks {
            let opens = chunk.text.matches("public int Method").count();
            let closes = chunk.text.matches("\n        }").count();
            assert!(closes >= opens, "chunk cut a method: {}", chunk.text);
        }
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn php_symbols_include_classes_traits_enums_functions_and_methods() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("PHP"));
        let text = "<?php\n\nnamespace App;\n\ninterface Reader { public function read(): string; }\n\ntrait Loggable { public function log(): void {} }\n\nenum State { case Ready; }\n\nfunction build_store(): Store { return new Store(); }\n\nclass Store implements Reader\n{\n    public function read(): string { return 'ok'; }\n}\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(has_symbol(&output, "Reader", SymbolKind::Interface, 5));
        assert!(has_symbol(&output, "Loggable", SymbolKind::Interface, 7));
        assert!(has_symbol(&output, "State", SymbolKind::Enum, 9));
        assert!(has_symbol(&output, "build_store", SymbolKind::Function, 11));
        assert!(has_symbol(&output, "Store", SymbolKind::Class, 13));
        assert!(has_symbol(&output, "read", SymbolKind::Method, 15));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn php_files_are_packed_by_declaration_and_named() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("PHP"));
        let text = "<?php\n\n/** Adds. */\nfunction add($a, $b) {\n    return $a + $b;\n}\n\nfunction sub($a, $b) {\n    return $a - $b;\n}\n";

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 1);
        assert_eq!(output.chunks[0].heading_path.as_deref(), Some("add, sub"));
        assert_covers_all_lines(&output.chunks, text);
    }

    #[test]
    fn large_php_classes_are_split_by_method_with_the_class_in_the_heading() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("PHP"));
        let padding = "        $padding = \"........................................\";\n".repeat(8);
        let methods = (1..=12)
            .map(|index| {
                format!(
                    "    /** Method {index}. */\n    public function method{index}(): int\n    {{\n{padding}        return {index};\n    }}\n"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!("<?php\n\nclass Store\n{{\n{methods}}}\n");

        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert!(output.chunks.len() > 3);
        assert!(output
            .chunks
            .iter()
            .skip(1)
            .all(|chunk| chunk.heading_path.as_deref().unwrap().starts_with("Store")));
        for chunk in &output.chunks {
            let opens = chunk.text.matches("public function method").count();
            let closes = chunk.text.matches("\n    }").count();
            assert!(closes >= opens, "chunk cut a method: {}", chunk.text);
        }
        assert_covers_all_lines(&output.chunks, &text);
    }

    #[test]
    fn malformed_code_still_produces_text_chunks() {
        let summary = artifact_summary(ArtifactType::CodeFile, Some("TypeScript"));
        let text = "function incomplete( {\n  return value\n";
        let output = index_artifact(&summary, text.as_bytes()).unwrap();

        assert_eq!(output.chunks.len(), 1);
        assert_eq!(output.chunks[0].start_line, Some(1));
    }

    /// Chunks must be contiguous and cover the file, so citations never point
    /// at lines that no chunk owns.
    fn assert_covers_all_lines(chunks: &[Chunk], text: &str) {
        let total = text.lines().count() as i64;
        assert_eq!(chunks.first().unwrap().start_line, Some(1));
        assert_eq!(chunks.last().unwrap().end_line, Some(total));
        for pair in chunks.windows(2) {
            assert_eq!(pair[1].start_line, pair[0].end_line.map(|line| line + 1));
        }
    }

    fn has_symbol(output: &IndexArtifactOutput, name: &str, kind: SymbolKind, line: i64) -> bool {
        output.symbols.iter().any(|symbol| {
            symbol.name == name
                && std::mem::discriminant(&symbol.kind) == std::mem::discriminant(&kind)
                && symbol.start_line == Some(line)
        })
    }

    fn artifact_summary(artifact_type: ArtifactType, language: Option<&str>) -> ArtifactSummary {
        ArtifactSummary {
            id: "artifact-id".to_owned(),
            workspace_id: "workspace-id".to_owned(),
            source_id: "source-id".to_owned(),
            source_name: "source".to_owned(),
            artifact_type,
            title: "file.md".to_owned(),
            path: "file.md".to_owned(),
            content_hash: "hash".to_owned(),
            mime_type: None,
            language: language.map(str::to_owned),
            size_bytes: 42,
            created_at: "now".to_owned(),
            updated_at: "now".to_owned(),
            indexed_at: None,
        }
    }
}
