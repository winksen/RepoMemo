//! What kind of document a file is, told from rules (V0.11.282): what its front matter says, the folder it is in, its name
//! or its title. A person's own choice is never changed by these.

use repomemo_domain::ArtifactType;

/// The kind a file's text, place, name or title gives it, and which of them did: `front_matter`, `folder`, `file_name` or
/// `title`. Only prose and API descriptions are told apart; anything else keeps the kind its extension gives it.
pub fn kind_from_rules(path: &str, title: &str, text: Option<&str>) -> Option<(ArtifactType, &'static str)> {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let (stem, extension) = name.rsplit_once('.')?;
    if matches!(stem, "openapi" | "swagger") && matches!(extension, "yaml" | "yml" | "json") {
        return Some((ArtifactType::ApiSpec, "file_name"));
    }
    if !matches!(extension, "md" | "mdx" | "txt" | "doc" | "docx" | "pdf") {
        return None;
    }
    if let Some(kind) = text.and_then(front_matter_kind) {
        return Some((kind, "front_matter"));
    }
    // The page that introduces a folder is not one of the records in it.
    if matches!(stem, "readme" | "index") {
        return None;
    }
    // The nearest folder speaks first.
    for folder in folders.rsplit('/') {
        let kind = match folder {
            "adr" | "adrs" | "decisions" => ArtifactType::Decision,
            "runbooks" => ArtifactType::Runbook,
            "postmortems" | "incidents" => ArtifactType::Incident,
            _ => continue,
        };
        return Some((kind, "folder"));
    }
    if matches!(extension, "md" | "mdx") && is_numbered_record(stem) {
        return Some((ArtifactType::Decision, "file_name"));
    }
    let heading = text.and_then(|text| text.lines().find_map(|line| line.strip_prefix("# ")));
    [Some(title), heading]
        .into_iter()
        .flatten()
        .find_map(title_kind)
        .map(|kind| (kind, "title"))
}

/// The kind a `type:` line in the block between two `---` at the top of a file names.
fn front_matter_kind(text: &str) -> Option<ArtifactType> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let value = lines
        .take(40)
        .take_while(|line| line.trim_end() != "---")
        .find_map(|line| line.strip_prefix("type:"))?;
    match value.trim().trim_matches(['"', '\'']).to_ascii_lowercase().as_str() {
        "decision" | "adr" | "rfc" => Some(ArtifactType::Decision),
        "runbook" => Some(ArtifactType::Runbook),
        "incident" | "postmortem" => Some(ArtifactType::Incident),
        "api" | "api_spec" | "openapi" => Some(ArtifactType::ApiSpec),
        _ => None,
    }
}

/// `0007-use-postgres`: four digits, a dash, then words. A date (`2026-03-01-notes`) is not one.
fn is_numbered_record(stem: &str) -> bool {
    let bytes = stem.as_bytes();
    bytes.len() > 5 && bytes[..4].iter().all(u8::is_ascii_digit) && bytes[4] == b'-' && bytes[5].is_ascii_alphabetic()
}

/// `ADR 12: …`, `RFC-7 …` or `Postmortem: …`.
fn title_kind(title: &str) -> Option<ArtifactType> {
    let title = title.trim().to_ascii_lowercase();
    [
        ("adr", ArtifactType::Decision),
        ("rfc", ArtifactType::Decision),
        ("postmortem", ArtifactType::Incident),
    ]
    .into_iter()
    .find(|(word, _)| {
        title
            .strip_prefix(word)
            .is_some_and(|rest| !rest.starts_with(char::is_alphabetic))
    })
    .map(|(_, kind)| kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(path: &str, text: Option<&str>) -> Option<(ArtifactType, &'static str)> {
        let title = path.rsplit('/').next().unwrap_or(path);
        kind_from_rules(path, title, text)
    }

    #[test]
    fn kinds_come_from_front_matter_folder_name_and_title() {
        let front = rule("notes/x.md", Some("---\ntype: \"runbook\"\n---\n# X"));
        assert_eq!(front, Some((ArtifactType::Runbook, "front_matter")));
        let folder = rule("docs/decisions/use-sqlite.md", None);
        assert_eq!(folder, Some((ArtifactType::Decision, "folder")));
        let numbered = rule("docs/0007-use-sqlite.md", None);
        assert_eq!(numbered, Some((ArtifactType::Decision, "file_name")));
        let spec = rule("api/openapi.yaml", None);
        assert_eq!(spec, Some((ArtifactType::ApiSpec, "file_name")));
        let titled = rule("a.md", Some("# Postmortem: the outage"));
        assert_eq!(titled, Some((ArtifactType::Incident, "title")));
    }

    #[test]
    fn dates_readmes_code_and_look_alikes_keep_their_kind() {
        for path in [
            "docs/2026-03-01-notes.md",
            "docs/decisions/README.md",
            "src/incidents/handler.ts",
            "Adrian.md",
            "guide.md",
        ] {
            assert_eq!(rule(path, None), None, "{path}");
        }
    }
}
