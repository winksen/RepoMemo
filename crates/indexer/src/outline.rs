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
pub(crate) fn declared(language: &str, text: &str) -> Vec<Declared> {
    let find: fn(&str) -> Option<(SymbolKind, String)> = match language {
        "SQL" => sql,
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
