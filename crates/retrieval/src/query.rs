//! What a typed search asks for (V0.14.84): words, and the signs that say more of them.

use crate::words;

/// The most words and phrases one search asks for: all of them, or any.
pub const MOST_OF_ALL: usize = 12;
const MOST_OF_ANY: usize = 16;

/// A search as the keyword index reads it.
#[derive(Debug, Default, PartialEq)]
pub struct Asked {
    /// Everything at once.
    pub all: Option<String>,
    /// What is in quotes, and any of the words that carry a meaning.
    pub any: Option<String>,
    /// What is in quotes: a result of another search must hold it too.
    pub held: Option<String>,
    /// What no result may hold.
    pub left_out: Option<String>,
    /// The words alone, for a search by meaning or by name.
    pub said: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Token<'a> {
    Words(Vec<&'a str>),
    Phrase(String),
    LeftOut(String),
    Or,
    Open,
    Close,
}

/// The parts of a query. A quote that is never closed is a sign like another.
fn tokens(query: &str) -> Vec<Token<'_>> {
    let (mut found, mut rest) = (Vec::new(), query);
    while let Some(start) = rest.find(['"', '“', '«']) {
        let (before, opened) = rest.split_at(start);
        let close = match opened.chars().next() {
            Some('“') => '”',
            Some('«') => '»',
            _ => '"',
        };
        let inside = &opened[opened.chars().next().map_or(0, char::len_utf8)..];
        let Some(end) = inside.find(close) else {
            push_words(before, &mut found);
            rest = inside;
            continue;
        };
        let phrase = words::plain(&inside[..end]);
        // `-"one two"` leaves the phrase out.
        let (before, is_out) = match before.strip_suffix('-') {
            Some(words) if words.is_empty() || words.ends_with([' ', '(']) => (words, true),
            _ => (before, false),
        };
        push_words(before, &mut found);
        if is_out {
            found.push(Token::LeftOut(phrase));
        } else if !phrase.is_empty() {
            found.push(Token::Phrase(phrase));
        }
        rest = &inside[end + close.len_utf8()..];
    }
    push_words(rest, &mut found);
    found
}

fn push_words<'a>(text: &'a str, found: &mut Vec<Token<'a>>) {
    let mut run: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        // `-docker` leaves the word out; `-5` and `--force` are words.
        let left_out = word
            .strip_prefix('-')
            .filter(|word| word.starts_with(char::is_alphabetic));
        if let Some(word) = left_out {
            close_run(&mut run, found);
            found.push(Token::LeftOut(words::plain(word)));
            continue;
        }
        if word == "OR" {
            close_run(&mut run, found);
            found.push(Token::Or);
            continue;
        }
        let inner = word.trim_start_matches('(');
        for _ in 0..word.len() - inner.len() {
            close_run(&mut run, found);
            found.push(Token::Open);
        }
        // `list()` keeps its brackets.
        let word = if inner.contains('(') {
            inner
        } else {
            inner.trim_end_matches(')')
        };
        if !word.is_empty() {
            run.push(word);
        }
        for _ in 0..inner.len() - word.len() {
            close_run(&mut run, found);
            found.push(Token::Close);
        }
    }
    close_run(&mut run, found);
}

fn close_run<'a>(run: &mut Vec<&'a str>, found: &mut Vec<Token<'a>>) {
    if !run.is_empty() {
        found.push(Token::Words(std::mem::take(run)));
    }
}

/// The words, the phrases and what is left out, for the person who asks how the search was read.
pub fn read_parts(query: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut said, mut phrases, mut left_out) = (Vec::new(), Vec::new(), Vec::new());
    for token in tokens(query) {
        match token {
            Token::Words(run) => said.extend(run.into_iter().map(str::to_owned)),
            Token::Phrase(phrase) => phrases.push(phrase),
            Token::LeftOut(text) => left_out.push(text),
            Token::Or | Token::Open | Token::Close => {}
        }
    }
    (said, phrases, left_out)
}

/// The words of a query that holds nothing but words.
pub fn plain_words(query: &str) -> Option<Vec<&str>> {
    let mut words = Vec::new();
    for token in tokens(query) {
        match token {
            Token::Words(run) => words.extend(run),
            _ => return None,
        }
    }
    Some(words)
}

/// The query with the other names of what it names: `API key` is `(API OR (application programming interface)) key`.
pub fn with_other_names(query: &str, names: &[Vec<String>]) -> String {
    let Some(typed) = plain_words(query).filter(|_| !names.is_empty()) else {
        return query.to_owned();
    };
    let lower = |text: &str| words::plain(text).to_lowercase();
    let known: Vec<Vec<String>> = names
        .iter()
        .map(|names| names.iter().map(|name| lower(name)).collect())
        .collect();
    let (mut at, mut said) = (0, Vec::new());
    while at < typed.len() {
        // The longest name that stands here.
        let longest = (1..=typed.len() - at).rev().find_map(|size| {
            let here = lower(&typed[at..at + size].join(" "));
            Some((
                size,
                known.iter().find(|names| !here.is_empty() && names.contains(&here))?,
            ))
        });
        let (size, names) = longest.unwrap_or((1, &known[0]));
        let here = typed[at..at + size].join(" ");
        if longest.is_some() {
            let others = names.iter().filter(|name| **name != lower(&here) && !name.is_empty());
            let others: String = others.map(|name| format!(" OR ({name})")).collect();
            said.push(format!("(({}){others})", words::plain(&here)));
        } else {
            said.push(here);
        }
        at += size;
    }
    said.join(" ")
}

/// Reads a query in the languages whose word endings the workspace knows.
pub fn read(query: &str, languages: &[String]) -> Asked {
    let tokens = tokens(query);
    let all = parts(&mut tokens.iter(), languages, MOST_OF_ALL, false);
    let any = parts(&mut tokens.iter(), languages, MOST_OF_ANY, true);
    let phrase = |(at, token): (usize, &Token)| match token {
        _ if in_brackets_or_either(&tokens, at) => None,
        Token::Phrase(phrase) => Some(quoted(phrase)),
        _ => None,
    };
    let held: Vec<String> = tokens.iter().enumerate().filter_map(phrase).collect();
    let out = tokens.iter().filter_map(|token| match token {
        Token::LeftOut(words) if !words.is_empty() => Some(quoted(words)),
        _ => None,
    });
    let left_out = joined(out.collect(), " OR ");
    let said = tokens.iter().filter_map(|token| match token {
        Token::Words(words) => Some(words.join(" ")),
        Token::Phrase(phrase) => Some(phrase.clone()),
        Token::LeftOut(_) => None,
        _ => None,
    });
    let said = said.collect::<Vec<_>>().join(" ");
    let held = joined(held, " AND ");
    let any = match (&held, joined(any, " OR ")) {
        (Some(held), Some(any)) => Some(format!("{held} AND ({any})")),
        (_, any) => any,
    };
    let without = |asked: Option<String>| match &left_out {
        Some(left_out) => asked.map(|asked| format!("({asked}) NOT ({left_out})")),
        None => asked,
    };
    Asked {
        all: without(joined(all, " AND ")),
        any: without(any),
        held,
        left_out,
        said,
    }
}

/// Whether a phrase is one of several choices, so that a result may do without it.
fn in_brackets_or_either(tokens: &[Token], at: usize) -> bool {
    let is_or = |at: Option<usize>| at.and_then(|at| tokens.get(at)) == Some(&Token::Or);
    tokens.contains(&Token::Open) || is_or(at.checked_sub(1)) || is_or(Some(at + 1))
}

fn quoted(words: &str) -> String {
    format!("\"{words}\"")
}

fn joined(parts: Vec<String>, by: &str) -> Option<String> {
    (!parts.is_empty()).then(|| parts.join(by))
}

/// What the words and phrases ask for, one after the other, up to the end or a closing bracket.
fn parts(tokens: &mut std::slice::Iter<Token>, languages: &[String], most: usize, skips: bool) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut either = false;
    while let Some(token) = tokens.next() {
        let mut next = match token {
            Token::Words(run) => {
                let skipped = |word: &str| skips && crate::STOPWORDS.contains(&word);
                words::query_parts(run, languages, most.saturating_sub(found.len()), skipped)
            }
            Token::Phrase(phrase) => vec![quoted(phrase)],
            Token::LeftOut(_) => continue,
            Token::Or => {
                either = !found.is_empty();
                continue;
            }
            Token::Open => {
                let inside = parts(tokens, languages, most.saturating_sub(found.len()), skips);
                let by = if skips { " OR " } else { " AND " };
                joined(inside, by)
                    .map(|inside| format!("({inside})"))
                    .into_iter()
                    .collect()
            }
            Token::Close => break,
        };
        if std::mem::take(&mut either) && !next.is_empty() {
            if let Some(before) = found.pop() {
                next[0] = format!("({before} OR {})", next[0]);
            }
        }
        for part in next {
            if !found.contains(&part) {
                found.push(part);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(query: &str) -> Asked {
        read(query, &[])
    }

    #[test]
    fn words_in_quotes_are_whole_and_in_order() {
        let read = asked("slow \"connection pool\"");
        assert_eq!(read.all.as_deref(), Some("\"slow\"* AND \"connection pool\""));
        assert_eq!(read.held.as_deref(), Some("\"connection pool\""));
        assert_eq!(read.said, "slow connection pool");
        assert_eq!(asked("«mise en route»").all.as_deref(), Some("\"mise en route\""));
        assert_eq!(asked("a 15\" screen").held, None);
    }

    #[test]
    fn a_word_after_a_minus_is_left_out() {
        let read = asked("deploy -docker");
        assert_eq!(read.all.as_deref(), Some("(\"deploy\"*) NOT (\"docker\")"));
        assert_eq!(read.said, "deploy");
        assert_eq!(asked("-docker").all, None);
        assert_eq!(asked("push --force -5").left_out, None);
    }

    #[test]
    fn a_term_is_asked_for_by_its_other_names() {
        let names = [vec!["API".to_owned(), "application interface".to_owned()]];
        assert_eq!(
            with_other_names("old api key", &names),
            "old ((api) OR (application interface)) key"
        );
        assert_eq!(
            with_other_names("application interface", &names),
            "((application interface) OR (api))"
        );
        assert_eq!(with_other_names("\"api\"", &names), "\"api\"");
    }

    #[test]
    fn either_word_or_group_will_do() {
        let read = asked("late invoice OR receipt");
        assert_eq!(
            read.all.as_deref(),
            Some("\"late\"* AND (\"invoice\"* OR \"receipt\"*)")
        );
        let read = asked("(late invoice) OR \"paid receipt\" -\"in draft\"");
        let all = "(((\"late\"* AND \"invoice\"*) OR \"paid receipt\")) NOT (\"in draft\")";
        assert_eq!(read.all.as_deref(), Some(all));
        assert_eq!(read.held, None);
        assert_eq!(
            asked("call list() now").all.as_deref(),
            Some("\"call\"* AND \"list\"* AND \"now\"*")
        );
    }
}
