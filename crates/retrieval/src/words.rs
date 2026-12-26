//! The words a text is found by beside the ones written in it (V0.14.74): the same word with another ending, and other ways to
//! write the same thing. A passage keeps them beside its text and a search asks for them too, so both sides read the same way.

use rust_stemmers::{Algorithm, Stemmer};

/// The languages whose word endings are known, by their two letters.
pub const LANGUAGES: &[(&str, &str, Algorithm)] = &[
    ("ar", "Arabic", Algorithm::Arabic),
    ("da", "Danish", Algorithm::Danish),
    ("nl", "Dutch", Algorithm::Dutch),
    ("en", "English", Algorithm::English),
    ("fi", "Finnish", Algorithm::Finnish),
    ("fr", "French", Algorithm::French),
    ("de", "German", Algorithm::German),
    ("el", "Greek", Algorithm::Greek),
    ("hu", "Hungarian", Algorithm::Hungarian),
    ("it", "Italian", Algorithm::Italian),
    ("no", "Norwegian", Algorithm::Norwegian),
    ("pt", "Portuguese", Algorithm::Portuguese),
    ("ro", "Romanian", Algorithm::Romanian),
    ("ru", "Russian", Algorithm::Russian),
    ("es", "Spanish", Algorithm::Spanish),
    ("sv", "Swedish", Algorithm::Swedish),
    ("ta", "Tamil", Algorithm::Tamil),
    ("tr", "Turkish", Algorithm::Turkish),
];

/// The language a text is written in, when that is plain and its word endings are known (V0.14.76).
pub fn language_of(text: &str) -> Option<&'static str> {
    use whatlang::Lang;
    let start: String = text.chars().take(4_000).collect();
    let found = whatlang::detect(&start).filter(whatlang::Info::is_reliable)?.lang();
    let code = match found {
        Lang::Ara => "ar",
        Lang::Dan => "da",
        Lang::Nld => "nl",
        Lang::Eng => "en",
        Lang::Fin => "fi",
        Lang::Fra => "fr",
        Lang::Deu => "de",
        Lang::Ell => "el",
        Lang::Hun => "hu",
        Lang::Ita => "it",
        Lang::Nob => "no",
        Lang::Por => "pt",
        Lang::Ron => "ro",
        Lang::Rus => "ru",
        Lang::Spa => "es",
        Lang::Swe => "sv",
        Lang::Tam => "ta",
        Lang::Tur => "tr",
        _ => return None,
    };
    Some(code)
}

/// The most words kept beside one passage.
const MAX_BESIDE: usize = 1_500;

/// A word without its ending, or nothing for a word too short to have one or a language that is not known.
fn stem(language: &str, word: &str) -> Option<String> {
    let (_, _, algorithm) = LANGUAGES.iter().find(|(code, ..)| *code == language)?;
    let letters = word.chars().count() > 2 && word.chars().all(char::is_alphabetic);
    letters.then(|| Stemmer::create(*algorithm).stem(word).into_owned())
}

/// A stem as it is kept: after letters that start no word, so that neither a word nor the start of one finds it.
fn marked(language: &str, stem: &str) -> String {
    format!("qqs{language}{stem}")
}

/// The words to keep beside a passage in `language`, separated by spaces.
pub fn beside(text: &str, language: &str) -> String {
    let mut found: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut keep = |word: String| {
        if found.len() < MAX_BESIDE && seen.insert(word.clone()) {
            found.push(word);
        }
    };
    let lower = text.to_lowercase();
    for word in lower.split(|letter: char| !letter.is_alphanumeric()) {
        // A word that is its own stem is found by itself.
        if let Some(stem) = stem(language, word).filter(|stem| stem != word) {
            keep(marked(language, &stem));
        }
    }
    for word in lower.split(|letter: char| !(letter.is_alphanumeric() || is_mark(letter))) {
        let plain = folded(word);
        if plain != word {
            keep(plain);
        }
        for pair in pairs(word) {
            keep(pair);
        }
    }
    let words: Vec<&str> = pieces(&lower).collect();
    for at in 0..words.len() {
        if let Some((_, quantity)) = quantity(&words[at..]) {
            keep(quantity);
        }
    }
    let words: Vec<&str> = date_pieces(&lower).collect();
    for at in 0..words.len() {
        if let Some((_, days)) = date(&words[at..]) {
            days.into_iter().for_each(&mut keep);
        }
    }
    found.join(" ")
}

/// One thing a query asks for, as the keyword index reads it: a word, or what it may also be written as. Says how many of the
/// words it took.
fn asked(words: &[&str], languages: &[String]) -> (usize, String) {
    if let Some((taken, days)) = date(words) {
        let days: Vec<String> = days.iter().map(|day| format!("\"{day}\"*")).collect();
        return (taken, format!("({} OR ({}))", days.join(" OR "), all(&words[..taken])));
    }
    if let Some((taken, same)) = quantity(words) {
        return (taken, format!("(\"{same}\" OR ({}))", all(&words[..taken])));
    }
    let word = words[0];
    let written = plain(word);
    if written.is_empty() {
        return (1, String::new());
    }
    let mut ways = vec![format!("\"{written}\"*")];
    let lower = word.to_lowercase();
    for language in languages {
        if let Some(stem) = stem(language, &lower) {
            ways.push(format!("\"{}\"", marked(language, &stem)));
            if stem != lower {
                ways.push(format!("\"{stem}\""));
            }
        }
    }
    let folded = folded(&lower);
    if folded != lower {
        ways.push(format!("\"{}\"*", plain(&folded)));
    }
    let pairs = pairs(&lower);
    if pairs.len() > 1 {
        let pairs: Vec<String> = pairs.iter().map(|pair| format!("\"{pair}\"")).collect();
        ways.push(format!("({})", pairs.join(" AND ")));
    }
    let parts = name_parts(word);
    if parts.len() > 1 {
        ways.push(format!("({})", all(&parts)));
    }
    // A way that two languages share would count twice.
    let mut seen = std::collections::HashSet::new();
    ways.retain(|way| seen.insert(way.clone()));
    if ways.len() == 1 {
        return (1, ways.remove(0));
    }
    (1, format!("({})", ways.join(" OR ")))
}

/// What each part of a query asks for, at most `most` of them. `skipped` says which words carry no meaning.
pub fn query_parts(query: &str, languages: &[String], most: usize, skipped: impl Fn(&str) -> bool) -> Vec<String> {
    let words: Vec<&str> = query.split_whitespace().collect();
    let (mut at, mut parts) = (0, Vec::new());
    while at < words.len() && parts.len() < most {
        let (taken, part) = asked(&words[at..], languages);
        let empty = part.is_empty() || (taken == 1 && skipped(&plain(words[at]).to_lowercase()));
        if !empty && !parts.contains(&part) {
            parts.push(part);
        }
        at += taken;
    }
    parts
}

/// Words that must all be there.
fn all(words: &[&str]) -> String {
    let words = words.iter().map(|word| plain(word)).filter(|word| !word.is_empty());
    words
        .map(|word| format!("\"{word}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

/// The pieces of a word with signs in it (`user.service`, `multi-tenant`), joined by a space: the index cuts at those signs too, so
/// the phrase finds what the glued word never could.
fn plain(word: &str) -> String {
    let pieces = word.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'));
    pieces.filter(|piece| !piece.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Vowel marks and other signs that Arabic and Hebrew are mostly written without.
fn is_mark(letter: char) -> bool {
    matches!(letter, '\u{0591}'..='\u{05C7}' | '\u{0610}'..='\u{061A}' | '\u{0640}' | '\u{064B}'..='\u{065F}' | '\u{0670}')
}

/// An Arabic or Hebrew word without its marks, and with one form for the letters people write several ways.
fn folded(word: &str) -> String {
    let one_form = |letter| match letter {
        'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
        'ى' | 'ئ' => 'ي',
        'ؤ' => 'و',
        'ة' => 'ه',
        other => other,
    };
    word.chars().filter(|letter| !is_mark(*letter)).map(one_form).collect()
}

/// Whether a script writes its words without spaces between them.
fn is_unspaced(letter: char) -> bool {
    matches!(letter, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{F900}'..='\u{FAFF}')
}

/// Every two neighbouring characters of a Chinese, Japanese or Korean text.
fn pairs(word: &str) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    let pairs = letters
        .windows(2)
        .filter(|pair| pair.iter().all(|letter| is_unspaced(*letter)));
    pairs.map(|pair| pair.iter().collect()).collect()
}

/// Units, with every way they are written.
const UNITS: &[&[&str]] = &[
    &["b", "byte", "bytes", "octet", "octets"],
    &["kb", "kib", "ko", "kilobyte", "kilobytes", "kilooctet", "kilooctets"],
    &[
        "mb",
        "mib",
        "mo",
        "megabyte",
        "megabytes",
        "mégaoctet",
        "mégaoctets",
        "megaoctets",
    ],
    &["gb", "gib", "go", "gigabyte", "gigabytes", "gigaoctet", "gigaoctets"],
    &["tb", "tib", "to", "terabyte", "terabytes", "téraoctet", "téraoctets"],
    &["ms", "millisecond", "milliseconds", "milliseconde", "millisecondes"],
    &["s", "sec", "secs", "second", "seconds", "seconde", "secondes"],
    &["min", "mins", "minute", "minutes"],
    &["h", "hr", "hrs", "hour", "hours", "heure", "heures"],
    &["d", "day", "days", "jour", "jours"],
    &[
        "mm",
        "millimeter",
        "millimeters",
        "millimetre",
        "millimetres",
        "millimètre",
        "millimètres",
    ],
    &[
        "cm",
        "centimeter",
        "centimeters",
        "centimetre",
        "centimetres",
        "centimètre",
        "centimètres",
    ],
    &["m", "meter", "meters", "metre", "metres", "mètre", "mètres"],
    &[
        "km",
        "kilometer",
        "kilometers",
        "kilometre",
        "kilometres",
        "kilomètre",
        "kilomètres",
    ],
    &["g", "gram", "grams", "gramme", "grammes"],
    &[
        "kg",
        "kilo",
        "kilos",
        "kilogram",
        "kilograms",
        "kilogramme",
        "kilogrammes",
    ],
    &["t", "ton", "tons", "tonne", "tonnes"],
    &["l", "liter", "liters", "litre", "litres"],
    &["%", "percent", "pourcent"],
    &["€", "eur", "euro", "euros"],
    &["$", "usd", "dollar", "dollars"],
    &["£", "gbp"],
];

/// The words of a text with the signs that belong to a quantity.
fn pieces(text: &str) -> impl Iterator<Item = &str> {
    let words = text.split(|letter: char| !(letter.is_alphanumeric() || "%€$£.,".contains(letter)));
    words
        .map(|word| word.trim_matches(['.', ',']))
        .filter(|word| !word.is_empty())
}

/// `10 MB`, `10MB` and `10 megabytes`, all as `qqn10mb`, and how many words that took.
fn quantity(words: &[&str]) -> Option<(usize, String)> {
    let first = words[0].to_lowercase();
    let first = first.trim_matches(['.', ',', '(', ')', ';', ':']);
    let (sign, first) = match first.strip_prefix(['€', '$', '£']) {
        Some(rest) => (&first[..first.len() - rest.len()], rest),
        None => ("", first),
    };
    let end = first
        .find(|letter: char| !(letter.is_ascii_digit() || letter == '.' || letter == ','))
        .unwrap_or(first.len());
    let (number, glued) = first.split_at(end);
    if !number.starts_with(|letter: char| letter.is_ascii_digit()) {
        return None;
    }
    let next = words.get(1).map(|word| word.to_lowercase()).unwrap_or_default();
    let next = next.trim_matches(['.', ',', '(', ')', ';', ':', '?']);
    let (taken, unit) = match (sign, glued) {
        ("", "") => (2, next),
        ("", glued) => (1, glued),
        (sign, _) => (1, sign),
    };
    let unit = UNITS.iter().find(|names| names.contains(&unit))?;
    let name = unit
        .iter()
        .find(|name| name.is_ascii() && name.chars().all(char::is_alphabetic))?;
    // `1,500` and `1500` are one number, and so are `1.5` and `1,5`.
    let number = match number.rsplit_once([',', '.']) {
        Some((whole, end)) if end.len() == 3 => format!("{whole}{end}").replace([',', '.'], ""),
        Some((whole, end)) => format!("{}x{end}", whole.replace([',', '.'], "")),
        None => number.to_owned(),
    };
    Some((taken, format!("qqn{number}{name}")))
}

/// The months in English and French, by the letters that tell them apart.
const MONTHS: &[(&str, u32)] = &[
    ("january", 1),
    ("janvier", 1),
    ("jan", 1),
    ("february", 2),
    ("février", 2),
    ("fevrier", 2),
    ("feb", 2),
    ("march", 3),
    ("mars", 3),
    ("mar", 3),
    ("april", 4),
    ("avril", 4),
    ("apr", 4),
    ("may", 5),
    ("mai", 5),
    ("june", 6),
    ("juin", 6),
    ("jun", 6),
    ("july", 7),
    ("juillet", 7),
    ("jul", 7),
    ("august", 8),
    ("août", 8),
    ("aout", 8),
    ("aug", 8),
    ("september", 9),
    ("septembre", 9),
    ("sept", 9),
    ("sep", 9),
    ("october", 10),
    ("octobre", 10),
    ("oct", 10),
    ("november", 11),
    ("novembre", 11),
    ("nov", 11),
    ("december", 12),
    ("décembre", 12),
    ("decembre", 12),
    ("dec", 12),
];

fn date_pieces(text: &str) -> impl Iterator<Item = &str> {
    let words = text.split(|letter: char| !(letter.is_alphanumeric() || "-/.".contains(letter)));
    words
        .map(|word| word.trim_matches(['-', '/', '.']))
        .filter(|word| !word.is_empty())
}

/// A date people write, as `qqd20250314`, or `qqd202503` when it names no day; and how many words it took. `03/04/2025` is two dates, since
/// nothing says which number is the month.
fn date(words: &[&str]) -> Option<(usize, Vec<String>)> {
    let lower: Vec<String> = words.iter().take(3).map(|word| word.to_lowercase()).collect();
    let words: Vec<&str> = lower
        .iter()
        .map(|word| word.trim_matches([',', '.', '(', ')', ';', ':', '?']))
        .collect();
    let year = |word: &str| {
        (word.len() == 4)
            .then(|| word.parse::<u32>().ok())
            .flatten()
            .filter(|year| (1900..2100).contains(year))
    };
    let day = |word: &str| {
        let word = word.trim_end_matches(|letter: char| letter.is_ascii_alphabetic());
        word.parse::<u32>().ok().filter(|day| (1..=31).contains(day))
    };
    let month = |word: &str| MONTHS.iter().find(|(name, _)| *name == word).map(|(_, month)| *month);
    let written = |year: u32, month: u32, day: u32| format!("qqd{year}{month:02}{day:02}");
    let at = |index: usize| words.get(index).copied().unwrap_or_default();
    if let (Some(d), Some(m), Some(y)) = (day(at(0)), month(at(1)), year(at(2))) {
        return Some((3, vec![written(y, m, d)]));
    }
    if let (Some(m), Some(d), Some(y)) = (month(at(0)), day(at(1)), year(at(2))) {
        return Some((3, vec![written(y, m, d)]));
    }
    if let (Some(m), Some(y)) = (month(at(0)), year(at(1))) {
        return Some((2, vec![format!("qqd{y}{m:02}")]));
    }
    // `2025-03-14T10:00` keeps its day.
    let first = at(0).split('t').next()?;
    let parts: Vec<&str> = first.split(['-', '/', '.']).collect();
    let valid = |month: u32| (1..=12).contains(&month);
    match parts[..] {
        [y, m] if first.contains('-') => {
            let (y, m) = (year(y)?, m.parse().ok().filter(|month| valid(*month))?);
            Some((1, vec![format!("qqd{y}{m:02}")]))
        }
        [y, m, d] if year(y).is_some() => {
            let (m, d) = (m.parse().ok().filter(|month| valid(*month))?, day(d)?);
            Some((1, vec![written(year(y)?, m, d)]))
        }
        [a, b, y] => {
            let (a, b, y) = (day(a)?, day(b)?, year(y)?);
            let mut days: Vec<String> = Vec::new();
            for (day, month) in [(a, b), (b, a)] {
                let written = written(y, month, day);
                if valid(month) && !days.contains(&written) {
                    days.push(written);
                }
            }
            (!days.is_empty()).then_some((1, days))
        }
        _ => None,
    }
}

/// The words inside a name written in one piece: `getUserById` and `get_user_by_id` are `get`, `user`, `by`, `id`. The index keeps them beside a
/// passage since V0.11.285.
fn name_parts(word: &str) -> Vec<&str> {
    let word = word.trim_matches(|letter: char| !letter.is_alphanumeric());
    if word.contains('_') {
        return word.split('_').filter(|part| part.len() > 1).collect();
    }
    if !word.chars().all(char::is_alphanumeric) {
        return Vec::new();
    }
    let letters: Vec<(usize, char)> = word.char_indices().collect();
    let (mut parts, mut start) = (Vec::new(), 0);
    for index in 1..letters.len() {
        let (at, letter) = letters[index];
        let before = letters[index - 1].1;
        let before_word = before.is_uppercase() && letters.get(index + 1).is_some_and(|(_, next)| next.is_lowercase());
        if letter.is_uppercase() && (before.is_lowercase() || before.is_ascii_digit() || before_word) {
            parts.push(&word[start..at]);
            start = at;
        }
    }
    parts.push(&word[start..]);
    // One letter alone is not kept beside a passage.
    parts.retain(|part| part.len() > 1);
    parts
}
