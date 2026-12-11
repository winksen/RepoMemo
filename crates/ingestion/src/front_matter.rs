//! The fields at the top of a Markdown file, between two `---` lines (V0.11.296). A field is `name: value` on one line; the
//! name is read in lower case and the value without its quotes. Nothing else of YAML is read.

/// The fields of a file's front matter, in the order written. A file without front matter has none.
pub fn front_matter_fields(text: &str) -> Vec<(String, String)> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Vec::new();
    }
    lines
        .take(60)
        .take_while(|line| line.trim_end() != "---")
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            let name = name.trim();
            (!name.is_empty() && !name.contains(' ') && !line.starts_with(char::is_whitespace)).then(|| {
                (
                    name.to_ascii_lowercase(),
                    value.trim().trim_matches(['"', '\'']).to_owned(),
                )
            })
        })
        .collect()
}

/// The items of a field's value: `a, b` or `[a, b]`, each without quotes.
pub fn front_matter_list(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|item| item.trim().trim_matches(['"', '\'']).to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_read_between_the_dashes_and_lists_are_split() {
        let text = "---\ntype: \"decision\"\nSupersedes: [docs/old.md, 'Older note']\n  nested: no\n---\n# Title\nstatus: not a field";
        let fields = front_matter_fields(text);
        assert_eq!(
            fields,
            vec![
                ("type".to_owned(), "decision".to_owned()),
                ("supersedes".to_owned(), "[docs/old.md, 'Older note']".to_owned()),
            ]
        );
        assert_eq!(front_matter_list(&fields[1].1), vec!["docs/old.md", "Older note"]);
        assert!(front_matter_fields("# No front matter").is_empty());
    }
}
