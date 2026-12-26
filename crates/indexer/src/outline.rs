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
        "Protocol Buffers" => message,
        "GraphQL" => return graphql(text),
        "YAML" if path.contains(".github/workflows/") => return keys_under(text, &["jobs"]),
        "YAML" if file.contains("compose") => return keys_under(text, &["services"]),
        "YAML" if file.contains("gitlab-ci") => return keys_under(text, &[]),
        "YAML" | "JSON" => return operations(text),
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

/// `message Crane {`, `service Port {`, `rpc Lift(Load) returns (Done);`
fn message(line: &str) -> Option<(SymbolKind, String)> {
    let mut words = line.split_whitespace();
    let kind = match words.next()? {
        "message" => SymbolKind::Class,
        "service" => SymbolKind::Interface,
        "enum" => SymbolKind::Enum,
        "rpc" => SymbolKind::Endpoint,
        _ => return None,
    };
    let name = words.next()?.split(['(', '{']).next()?;
    let is_name = name.chars().all(|letter| letter.is_alphanumeric() || letter == '_');
    (is_name && !name.is_empty()).then(|| (kind, name.to_owned()))
}

/// The types of a GraphQL schema, and each operation of its `Query`, `Mutation` and `Subscription`.
fn graphql(text: &str) -> Vec<Declared> {
    let (mut found, mut of_operations) = (Vec::new(), false);
    for (row, line) in text.lines().enumerate() {
        let written = line.trim_start();
        let words: Vec<&str> = written
            .split(|sign: char| !(sign.is_alphanumeric() || sign == '_'))
            .collect();
        let words = if words[0] == "extend" { &words[1..] } else { &words[..] };
        let kind = match (words[0], written.len() == line.len()) {
            ("type" | "input", true) => SymbolKind::Class,
            ("interface" | "union", true) => SymbolKind::Interface,
            ("enum", true) => SymbolKind::Enum,
            ("scalar", true) => SymbolKind::TypeAlias,
            ("query" | "mutation" | "subscription" | "fragment", true) => SymbolKind::Endpoint,
            (_, true) => {
                of_operations &= !written.starts_with('}');
                continue;
            }
            (field, false) if of_operations && !field.is_empty() && written.contains(':') => {
                let name = field.to_owned();
                let kind = SymbolKind::Endpoint;
                found.push(Declared { row, kind, name });
                continue;
            }
            _ => continue,
        };
        let Some(name) = words.get(1).filter(|name| !name.is_empty()) else {
            continue;
        };
        of_operations = matches!(*name, "Query" | "Mutation" | "Subscription");
        let name = (*name).to_owned();
        found.push(Declared { row, kind, name });
    }
    found
}

/// The operations of an OpenAPI file, in YAML or in JSON written one key a line: `GET /cranes`, and its `operationId`.
fn operations(text: &str) -> Vec<Declared> {
    let start: String = text.chars().take(4_000).collect();
    if !(start.contains("openapi") || start.contains("swagger")) {
        return Vec::new();
    }
    let (mut found, mut route) = (Vec::new(), None);
    for (row, line) in text.lines().enumerate() {
        let Some((key, value)) = line.trim().split_once(':') else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let key = key.trim_matches(['"', '\'', ' ']);
        if key.starts_with('/') {
            route = Some((indent, key.to_owned()));
        }
        let Some((outer, path)) = &route else { continue };
        if indent < *outer {
            route = None;
        } else if indent > *outer && ["get", "put", "post", "delete", "patch", "head", "options"].contains(&key) {
            let name = format!("{} {path}", key.to_ascii_uppercase());
            let kind = SymbolKind::Endpoint;
            found.push(Declared { row, kind, name });
        } else if key == "operationId" {
            let name = value.trim_matches(['"', '\'', ' ', ',']).to_owned();
            let kind = SymbolKind::Function;
            found.push(Declared { row, kind, name });
        }
    }
    found
}
