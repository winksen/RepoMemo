//! Declarations read line by line, where a grammar would not help: SQL, whose dialects differ (V0.14.62), and files
//! that describe builds, services and messages (V0.14.65).

use repomemo_domain::SymbolKind;

/// Something a line declares; it goes on until the next one.
pub(crate) struct Declared {
    pub row: usize,
    pub kind: SymbolKind,
    pub name: String,
}

/// What the lines of a file declare, or nothing when it is of no kind read here.
pub(crate) fn declared(path: &str, language: &str, text: &str) -> Vec<Declared> {
    let path = path.to_ascii_lowercase().replace('\\', "/");
    let file = path.rsplit('/').next().unwrap_or(&path);
    let find: fn(&str) -> Option<(SymbolKind, String)> = match language {
        "SQL" => sql,
        "Dockerfile" => stage,
        "Makefile" => target,
        "YAML" if path.contains(".github/workflows/") => return keys_under(text, &["jobs"]),
        "YAML" if file.contains("compose") => return keys_under(text, &["services"]),
        "YAML" if file.contains("gitlab-ci") => return keys_under(text, &[]),
        _ => return Vec::new(),
    };
    let lines = text.lines().enumerate();
    lines
        .filter_map(|(row, line)| find(line).map(|(kind, name)| Declared { row, kind, name }))
        .collect()
}

/// `CREATE OR REPLACE FUNCTION port.lift(…)`
fn sql(line: &str) -> Option<(SymbolKind, String)> {
    let mut words = line.split_whitespace();
    if !words.next()?.eq_ignore_ascii_case("create") {
        return None;
    }
    let kind = words.by_ref().take(6).find_map(|word| {
        Some(match word.to_ascii_uppercase().as_str() {
            "TABLE" | "VIEW" => SymbolKind::Class,
            "FUNCTION" | "PROCEDURE" | "PROC" | "TRIGGER" => SymbolKind::Function,
            "TYPE" | "DOMAIN" => SymbolKind::TypeAlias,
            "INDEX" | "SEQUENCE" => SymbolKind::Config,
            _ => return None,
        })
    })?;
    let is_name = |word: &&str| !["IF", "NOT", "EXISTS", "CONCURRENTLY"].contains(&word.to_ascii_uppercase().as_str());
    let name = words.find(is_name)?.split('(').next()?;
    let name = name.replace(['"', '`', '[', ']', ';'], "");
    (!name.is_empty()).then_some((kind, name))
}

/// `FROM rust:1.90 AS build`
fn stage(line: &str) -> Option<(SymbolKind, String)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if !words.first()?.eq_ignore_ascii_case("from") {
        return None;
    }
    let named = words.iter().position(|word| word.eq_ignore_ascii_case("as"));
    let name = named.and_then(|at| words.get(at + 1));
    // Without a name, the image it starts from; `--platform=…` comes before it.
    let name = name.or_else(|| words[1..].iter().find(|word| !word.starts_with("--")))?;
    Some((SymbolKind::Config, (*name).to_owned()))
}

/// `build: src` of a Makefile, and not a setting (`CC := gcc`) or a rule for every file (`%.o:`).
fn target(line: &str) -> Option<(SymbolKind, String)> {
    let (name, rest) = line.split_once(':')?;
    let plain = |letter: char| letter.is_alphanumeric() || "-_./".contains(letter);
    let is_target =
        !rest.starts_with('=') && !rest.starts_with(":=") && !name.starts_with('.') && name.chars().all(plain);
    (is_target && !name.is_empty()).then(|| (SymbolKind::Config, name.to_owned()))
}

/// The keys one level below a path of keys of a YAML file: the jobs of a workflow, the services of a Compose file.
fn keys_under(text: &str, path: &[&str]) -> Vec<Declared> {
    let mut found = Vec::new();
    let mut open: Vec<(usize, &str)> = Vec::new();
    for (row, line) in text.lines().enumerate() {
        let Some((indent, key)) = yaml_key(line) else { continue };
        open.retain(|(before, _)| *before < indent);
        if open.iter().map(|(_, key)| *key).eq(path.iter().copied()) {
            found.push(Declared {
                row,
                kind: SymbolKind::Config,
                name: key.to_owned(),
            });
        }
        open.push((indent, key));
    }
    found
}

/// How far a key of YAML is from the margin, and the key.
fn yaml_key(line: &str) -> Option<(usize, &str)> {
    let written = line.trim_start();
    if written.starts_with(['#', '-']) {
        return None;
    }
    let end = written
        .find(": ")
        .or_else(|| written.trim_end().strip_suffix(':').map(str::len))?;
    let key = written[..end].trim().trim_matches(['"', '\'']);
    (!key.is_empty()).then(|| (line.len() - written.len(), key))
}
