//! The links written in a document (V0.11.288): Markdown links to other files, `[[wiki]]` links and addresses of files in
//! RepoMemo. Links out to the web are not kept.

/// The most links kept from one document.
const MAX_LINKS: usize = 200;

/// A link as it is stored: its kind (`path`, `name` or `id`) and what it points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLink {
    pub kind: &'static str,
    pub target: String,
}

/// The links in a Markdown document at `path`, each once, in the order written. What stands in code is not a link.
pub fn extract_links(path: &str, text: &str) -> Vec<DocumentLink> {
    let path = path.replace('\\', "/");
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut found: Vec<DocumentLink> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        let start = line.trim_start();
        if start.starts_with("```") || start.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        // Every second piece between backticks is inline code.
        let line: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
        let wiki = line.split("[[").skip(1).filter_map(|part| {
            let (inside, _) = part.split_once("]]")?;
            let name = inside.split(['|', '#']).next()?.trim();
            (!name.is_empty()).then(|| DocumentLink {
                kind: "name",
                target: name.to_lowercase(),
            })
        });
        let markdown = line.split("](").skip(1).filter_map(|part| {
            let (inside, _) = part.split_once(')')?;
            let inside = inside.trim();
            // `<a name with spaces.md>`, or an address with an optional title after a space.
            let address = match inside.strip_prefix('<') {
                Some(rest) => rest.split('>').next()?,
                None => inside.split(' ').next()?,
            };
            link_to(folder, address)
        });
        for link in wiki.chain(markdown) {
            if found.len() >= MAX_LINKS {
                return found;
            }
            if !found.contains(&link) {
                found.push(link);
            }
        }
    }
    found
}

/// What a Markdown link's address points at, if it points at a file.
fn link_to(folder: &str, address: &str) -> Option<DocumentLink> {
    if let Some((before, id)) = address.split_once("/artifacts/") {
        if before.contains("/spaces/") {
            let id = id.split(['/', '?', '#']).next()?;
            return (!id.is_empty()).then(|| DocumentLink {
                kind: "id",
                target: id.to_owned(),
            });
        }
    }
    // A scheme (`https:`, `mailto:`) leaves the workspace.
    if address
        .split(['/', '#', '?'])
        .next()
        .is_some_and(|first| first.contains(':'))
        || address.starts_with("//")
    {
        return None;
    }
    let address = percent_decoded(address.split(['#', '?']).next()?);
    // Without an extension it is a folder or a page of a site, not a file.
    let (_, extension) = address.rsplit('/').next()?.rsplit_once('.')?;
    if extension.is_empty() || extension.len() > 5 || !extension.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let mut parts: Vec<&str> = if address.starts_with('/') {
        Vec::new()
    } else {
        folder.split('/').filter(|part| !part.is_empty()).collect()
    };
    for part in address.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    (!parts.is_empty()).then(|| DocumentLink {
        kind: "path",
        target: parts.join("/").to_lowercase(),
    })
}

/// `a%20b.md` is `a b.md`. What is not a code of two hex digits stays as written.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let code = (bytes[index] == b'%')
            .then(|| bytes.get(index + 1..index + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match code {
            Some(byte) => {
                out.push(byte);
                index += 3;
            }
            None => {
                out.push(bytes[index]);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(path: &str, text: &str) -> Vec<(&'static str, String)> {
        extract_links(path, text)
            .into_iter()
            .map(|link| (link.kind, link.target))
            .collect()
    }

    #[test]
    fn links_are_resolved_against_the_files_folder() {
        let text = "[a](b.md) and [up](../Guide.md#part) and [root](/docs/c%20d.md \"title\") [[Retry policy|retries]]";
        assert_eq!(
            targets("docs/ops/run.md", text),
            [
                ("name", "retry policy".to_owned()),
                ("path", "docs/ops/b.md".to_owned()),
                ("path", "docs/guide.md".to_owned()),
                ("path", "docs/c d.md".to_owned()),
            ]
        );
    }

    #[test]
    fn web_links_folders_and_code_are_left_out() {
        let text =
            "[w](https://example.com/a.md) [m](mailto:a@b.co) [f](sub/) [s](#part)\n`[c](x.md)`\n```\n[d](y.md)\n```";
        assert_eq!(targets("a.md", text), []);
        assert_eq!(
            targets("a.md", "[f](https://host/spaces/w1/artifacts/abc?x=1)"),
            [("id", "abc".to_owned())]
        );
    }
}
