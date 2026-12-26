//! Text written with marks other than Markdown's, read with headings marked as in Markdown (V0.14.51).

/// reStructuredText: a heading is a line with a line of signs under it, its level the order those signs come in.
pub(crate) fn restructured(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let signs = |line: &str| {
        let line = line.trim_end();
        let first = line.chars().next().filter(char::is_ascii_punctuation)?;
        (line.len() > 2 && line.chars().all(|sign| sign == first)).then_some(first)
    };
    let (mut read, mut levels, mut at) = (String::new(), Vec::new(), 0);
    while let Some(line) = lines.get(at) {
        let title = |at: usize| {
            lines
                .get(at)
                .filter(|line| !line.trim().is_empty() && signs(line).is_none())
        };
        let under = |at: usize| lines.get(at).and_then(|line| signs(line));
        // With a line above too, or only under.
        let heading = match (signs(line), title(at), title(at + 1)) {
            (Some(above), _, Some(title)) if under(at + 2) == Some(above) => Some((title, (above, true), 3)),
            (_, Some(title), _) if !title.starts_with(' ') => under(at + 1).map(|sign| (title, (sign, false), 2)),
            _ => None,
        };
        if let Some((title, style, length)) = heading {
            let level = levels.iter().position(|known| *known == style).unwrap_or(levels.len());
            if level == levels.len() {
                levels.push(style);
            }
            read.push_str(&format!("{} {}\n", "#".repeat((level + 1).min(6)), title.trim()));
            at += length;
            continue;
        }
        at += 1;
        let trimmed = line.trim_start();
        // `.. note:: Text` keeps its text; a comment, a label and an option of a directive are no text.
        if let Some(marked) = trimmed.strip_prefix(".. ") {
            if let Some((_, words)) = marked.split_once(":: ") {
                read.push_str(&format!("{}\n", words.trim()));
            }
        } else if !(line.starts_with(' ') && trimmed.starts_with(':')) && signs(line).is_none() {
            read.push_str(&format!("{}\n", roles(line)));
        }
    }
    read.trim().to_owned()
}

/// `` :doc:`the guide <guide>` `` as `the guide`, and ``` ``code`` ``` as `` `code` ``.
fn roles(line: &str) -> String {
    let line = line.replace("``", "\u{1}");
    let mut read = String::new();
    for (at, part) in line.split('`').enumerate() {
        if at % 2 == 1 {
            read.push_str(part.split(" <").next().unwrap_or(part));
            continue;
        }
        let part = if at > 0 { part.trim_start_matches('_') } else { part };
        let kept = match part.strip_suffix(':').and_then(|part| part.rsplit_once(':')) {
            Some((before, role))
                if !role.is_empty() && role.chars().all(|sign| sign.is_alphanumeric() || sign == '-') =>
            {
                before
            }
            _ => part,
        };
        read.push_str(kept);
    }
    read.replace('\u{1}', "`")
}

/// AsciiDoc: `== Title` headings, blocks between `----`, and settings that are no text.
pub(crate) fn asciidoc(text: &str) -> String {
    let (mut read, mut code) = (String::new(), false);
    for line in text.lines() {
        let line = line.trim_end();
        let level = line.chars().take_while(|sign| *sign == '=').count();
        if matches!(line, "----" | "....") {
            code = !code;
            read.push_str("```\n");
        } else if code {
            read.push_str(&format!("{line}\n"));
        } else if (1..=6).contains(&level) && line[level..].starts_with(' ') {
            read.push_str(&format!("{} {}\n", "#".repeat(level), line[level..].trim()));
        } else if line.starts_with("//")
            || (line.starts_with('[') && line.ends_with(']'))
            || (line.starts_with(':') && line[1..].contains(':'))
            || matches!(line, "====" | "****" | "____" | "|===" | "--" | "+")
        {
            // Settings, comments and the edges of blocks.
        } else {
            // A block's title is written `.Title`.
            let titled = line
                .strip_prefix('.')
                .filter(|title| title.starts_with(char::is_alphanumeric));
            read.push_str(&format!("{}\n", titled.unwrap_or(line)));
        }
    }
    read.trim().to_owned()
}

/// Org mode: `* Title` headings, blocks of code, and drawers and settings that are no text.
pub(crate) fn org(text: &str) -> String {
    let (mut read, mut drawer) = (String::new(), false);
    for line in text.lines() {
        let line = line.trim_end();
        let level = line.chars().take_while(|sign| *sign == '*').count();
        let word = line.trim_start().to_ascii_lowercase();
        if word.starts_with(':') && word.ends_with(':') && !word.contains(' ') && word.len() > 2 {
            drawer = word != ":end:";
        } else if drawer {
            // The properties of a heading.
        } else if level > 0 && line[level..].starts_with(' ') {
            let title = line[level..].trim();
            // `Title   :tag:tag:`
            let title = match title.rsplit_once(' ') {
                Some((title, tags)) if tags.len() > 2 && tags.starts_with(':') && tags.ends_with(':') => title.trim(),
                _ => title,
            };
            read.push_str(&format!("{} {title}\n", "#".repeat(level.min(6))));
        } else if word.starts_with("#+title:") {
            read.push_str(&format!("# {}\n", line.trim_start()[8..].trim()));
        } else if word.starts_with("#+begin_src") || word.starts_with("#+end_src") {
            read.push_str("```\n");
        } else if !(word.starts_with("#+") || word.starts_with("# ") || word == "#") {
            read.push_str(&format!("{line}\n"));
        }
    }
    read.trim().to_owned()
}

/// LaTeX: the text of the document, its sections as headings, without the commands around the words.
pub(crate) fn latex(text: &str) -> String {
    let start = text
        .find("\\begin{document}")
        .map_or(0, |at| at + "\\begin{document}".len());
    // The title is said before the document begins.
    let title = text
        .find("\\title{")
        .and_then(|at| argument(&text[at + "\\title".len()..]));
    let mut read = title.map_or(String::new(), |(title, _)| format!("# {}\n", latex_words(title).trim()));
    let body = text[start..].split("\\end{document}").next().unwrap_or_default();
    let body: Vec<&str> = body.lines().map(without_comment).collect();
    read.push_str(&latex_words(&body.join("\n")));
    let mut lines: Vec<&str> = read.lines().map(str::trim).collect();
    lines.dedup_by(|line, before| line.is_empty() && before.is_empty());
    lines.join("\n").trim().to_owned()
}

fn without_comment(line: &str) -> &str {
    let mut escaped = false;
    for (at, sign) in line.char_indices() {
        if sign == '%' && !escaped {
            return &line[..at];
        }
        escaped = sign == '\\' && !escaped;
    }
    line
}

/// What is between the braces a text starts with, and where it goes on.
fn argument(text: &str) -> Option<(&str, usize)> {
    if !text.starts_with('{') {
        return None;
    }
    let mut depth = 0;
    let mut escaped = false;
    for (at, sign) in text.char_indices() {
        match sign {
            '{' if !escaped => depth += 1,
            '}' if !escaped => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((&text[1..at], at + 1));
        }
        escaped = sign == '\\' && !escaped;
    }
    None
}

fn latex_words(text: &str) -> String {
    const HEADINGS: &[(&str, usize)] = &[
        ("part", 1),
        ("chapter", 1),
        ("section", 2),
        ("subsection", 3),
        ("subsubsection", 4),
        ("paragraph", 5),
    ];
    // Their argument is a name or a measure, not words.
    const NO_WORDS: &[&str] = &[
        "label",
        "ref",
        "eqref",
        "pageref",
        "cite",
        "citep",
        "citet",
        "input",
        "include",
        "includegraphics",
        "vspace",
        "hspace",
        "bibliography",
        "bibliographystyle",
        "usepackage",
        "documentclass",
        "begin",
        "end",
        "autoref",
        "cref",
        "pagestyle",
        "thispagestyle",
        "setlength",
        "newcommand",
        "renewcommand",
    ];
    let (mut read, mut rest) = (String::new(), text);
    while let Some(at) = rest.find(['\\', '{', '}', '~']) {
        read.push_str(&rest[..at]);
        let sign = &rest[at..at + 1];
        rest = &rest[at + 1..];
        if sign != "\\" {
            read.push_str(if sign == "~" { " " } else { "" });
            continue;
        }
        let length = rest
            .find(|sign: char| !sign.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        if length == 0 {
            let Some(sign) = rest.chars().next() else { break };
            rest = &rest[sign.len_utf8()..];
            match accent(sign) {
                // `\'e` and `\'{e}`.
                Some(mark) if rest.trim_start_matches('{').starts_with(char::is_alphabetic) => {
                    let braced = rest.starts_with('{');
                    rest = rest.trim_start_matches('{');
                    let letter = rest.chars().next().unwrap_or_default();
                    read.push_str(&composed(letter, mark));
                    rest = &rest[letter.len_utf8()..];
                    if braced {
                        rest = rest.strip_prefix('}').unwrap_or(rest);
                    }
                }
                _ => match sign {
                    '\\' => read.push('\n'),
                    '%' | '&' | '$' | '#' | '_' | '{' | '}' => read.push(sign),
                    _ => read.push(' '),
                },
            }
            continue;
        }
        let command = &rest[..length];
        rest = rest[length..].trim_start_matches('*');
        // Settings between square brackets.
        if rest.starts_with('[') {
            rest = rest.find(']').map_or(rest, |end| &rest[end + 1..]);
        }
        if let Some((_, level)) = HEADINGS.iter().find(|(name, _)| *name == command) {
            if let Some((title, length)) = argument(rest) {
                let title = latex_words(title).split_whitespace().collect::<Vec<_>>().join(" ");
                read.push_str(&format!("\n{} {title}\n", "#".repeat(*level)));
                rest = &rest[length..];
            }
        } else if NO_WORDS.contains(&command) {
            while let Some((_, length)) = argument(rest) {
                rest = &rest[length..];
            }
        } else if command == "item" {
            read.push_str("- ");
            rest = rest.trim_start();
        } else if let Some(letters) = [("oe", "œ"), ("ae", "æ"), ("ss", "ß"), ("ldots", "…"), ("dots", "…")]
            .iter()
            .find(|(name, _)| *name == command)
        {
            read.push_str(letters.1);
            rest = rest.trim_start_matches(' ');
        }
    }
    read.push_str(rest);
    read
}

/// The mark a command puts on the letter after it, among those of [`composed`].
fn accent(sign: char) -> Option<usize> {
    ['\'', '`', '^', '"', '~'].iter().position(|known| *known == sign)
}

fn composed(letter: char, mark: usize) -> String {
    const LETTERS: &[(char, &str)] = &[
        ('a', "áàâäã"),
        ('e', "éèêëẽ"),
        ('i', "íìîïĩ"),
        ('o', "óòôöõ"),
        ('u', "úùûüũ"),
    ];
    let plain = letter.to_ascii_lowercase();
    let marked = match (plain, mark) {
        ('n', 4) => Some('ñ'),
        _ => LETTERS
            .iter()
            .find(|(known, _)| *known == plain)
            .and_then(|(_, marked)| marked.chars().nth(mark)),
    };
    match marked {
        Some(marked) if letter.is_ascii_uppercase() => marked.to_uppercase().collect(),
        Some(marked) => marked.to_string(),
        None => letter.to_string(),
    }
}
