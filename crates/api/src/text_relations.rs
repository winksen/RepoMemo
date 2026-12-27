//! How files relate by what is written in them, with no model: a reference number they both quote, uncommon words they
//! share, the same document in another version, or a small folder they were put in together. Every link says why.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use repomemo_domain::{KnowledgeEdge, KnowledgeEdgeKind};

/// A reference quoted in more files than this says nothing about any two of them (a company's own phone number).
const MAX_FILES_PER_REFERENCE: usize = 6;
/// The words that describe a file, and how many two files must share to be about the same thing.
const TERMS_PER_FILE: usize = 20;
const SHARED_TERMS: usize = 3;
const SUBJECT_NEIGHBOURS: usize = 3;
/// A folder with more files than this is a drawer, not a relation.
const MAX_FOLDER_FILES: usize = 8;

/// Words that tell versions and copies of one document apart.
const VERSION_MARKS: [&str; 14] = [
    "copy",
    "copie",
    "final",
    "finale",
    "draft",
    "brouillon",
    "signed",
    "signe",
    "signé",
    "compressed",
    "scan",
    "new",
    "old",
    "rev",
];

pub(crate) struct TextFile<'a> {
    pub id: &'a str,
    pub title: &'a str,
    /// The folder the file sits in: its id and name.
    pub folder: Option<(&'a str, &'a str)>,
    /// The opening of its indexed text.
    pub text: &'a str,
}

type Pairs = BTreeMap<(usize, usize), Vec<String>>;

pub(crate) fn text_relations(files: &[TextFile<'_>]) -> Vec<KnowledgeEdge> {
    let mut edges = Vec::new();
    let mut add = |kind: KnowledgeEdgeKind, pair: (usize, usize), weight: f64, reason: String| {
        edges.push(KnowledgeEdge {
            source: files[pair.0].id.to_owned(),
            target: files[pair.1].id.to_owned(),
            kind,
            weight,
            reason: Some(reason),
        });
    };
    let mut related: HashSet<(usize, usize)> = HashSet::new();

    for (pair, shared) in reference_pairs(files) {
        related.insert(pair);
        let shown = shared.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        let more = shared.len().saturating_sub(3);
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        add(
            KnowledgeEdgeKind::Reference,
            pair,
            (shared.len() as f64 / 3.0).min(1.0),
            format!("Both quote {shown}{more}"),
        );
    }
    for (pair, shared) in subject_pairs(files) {
        related.insert(pair);
        let shown = shared.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
        add(
            KnowledgeEdgeKind::Subject,
            pair,
            shared.len() as f64 / TERMS_PER_FILE as f64,
            format!("Shared words: {shown}"),
        );
    }

    let mut versions: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut folders: BTreeMap<&str, (&str, Vec<usize>)> = BTreeMap::new();
    for (index, file) in files.iter().enumerate() {
        let stem = title_stem(file.title);
        if stem.chars().count() >= 5 {
            versions.entry(stem).or_default().push(index);
        }
        if let Some((id, name)) = file.folder {
            folders.entry(id).or_insert((name, Vec::new())).1.push(index);
        }
    }
    // A chain, not every pair: ten versions are nine lines.
    for members in versions.values() {
        for pair in members.windows(2) {
            let pair = (pair[0], pair[1]);
            related.insert(pair);
            add(
                KnowledgeEdgeKind::Version,
                pair,
                1.0,
                "Same name, apart from version, date or copy marks".to_owned(),
            );
        }
    }
    for (name, members) in folders.values() {
        if members.len() > MAX_FOLDER_FILES {
            continue;
        }
        for (at, &first) in members.iter().enumerate() {
            for &second in &members[at + 1..] {
                // Only where nothing better already joins them.
                if !related.contains(&(first, second)) {
                    add(
                        KnowledgeEdgeKind::Folder,
                        (first, second),
                        0.3,
                        format!("Both in the folder {name}"),
                    );
                }
            }
        }
    }
    edges
}

/// Pairs of files quoting the same number or address, with what they quote.
fn reference_pairs(files: &[TextFile<'_>]) -> Pairs {
    let mut quoted: BTreeMap<String, (String, BTreeSet<usize>)> = BTreeMap::new();
    for (index, file) in files.iter().enumerate() {
        for (key, shown) in references(file.text) {
            quoted.entry(key).or_insert((shown, BTreeSet::new())).1.insert(index);
        }
    }
    let mut pairs = Pairs::new();
    for (shown, holders) in quoted.into_values() {
        if holders.len() < 2 || holders.len() > MAX_FILES_PER_REFERENCE {
            continue;
        }
        let holders: Vec<usize> = holders.into_iter().collect();
        for (at, &first) in holders.iter().enumerate() {
            for &second in &holders[at + 1..] {
                pairs.entry((first, second)).or_default().push(shown.clone());
            }
        }
    }
    pairs
}

/// The e-mail addresses and long numbers of a text (file, contract, account and phone numbers), each as what is compared
/// and what is shown. Dates and amounts are not references.
fn references(text: &str) -> Vec<(String, String)> {
    let tokens: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || "()[]<>{}\"';:|,=".contains(c))
        .map(|token| token.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|token| !token.is_empty())
        .collect();
    // A number written in groups (`06 12 34 56 78`, `FR76 3000 6000 ...`) is read as one.
    let group = |token: &str| token.len() <= 4 && token.bytes().all(|b| b.is_ascii_digit());
    let iban_head = |token: &str| {
        let bytes = token.as_bytes();
        bytes.len() == 4 && bytes[..2].iter().all(u8::is_ascii_uppercase) && bytes[2..].iter().all(u8::is_ascii_digit)
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        let token = tokens[at];
        if group(token) || iban_head(token) {
            let mut end = at + 1;
            while end < tokens.len() && group(tokens[end]) {
                end += 1;
            }
            if end - at >= 3 {
                let joined = tokens[at..end].concat();
                if joined.bytes().filter(u8::is_ascii_digit).count() >= 10 {
                    found.push((joined, tokens[at..end].join(" ")));
                }
                at = end;
                continue;
            }
        }
        at += 1;
        if let Some((user, domain)) = token.split_once('@') {
            if !user.is_empty() && domain.contains('.') {
                found.push((token.to_lowercase(), token.to_lowercase()));
            }
            continue;
        }
        let digits = token.bytes().filter(u8::is_ascii_digit).count();
        let written_as_reference = token.chars().all(|c| c.is_ascii_alphanumeric() || "-/._".contains(c));
        if digits >= 6 && token.len() <= 40 && written_as_reference && !is_date_or_amount(token) {
            let key = token.chars().filter(char::is_ascii_alphanumeric).collect::<String>();
            found.push((key.to_uppercase(), token.to_owned()));
        }
    }
    found
}

fn is_date_or_amount(token: &str) -> bool {
    let parts: Vec<&str> = token.split(['-', '/', '.', '_']).collect();
    if !parts
        .iter()
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let year = |part: &str| part.len() == 4 && (part.starts_with("19") || part.starts_with("20"));
    match parts.as_slice() {
        // 20210412 and round sums.
        [one] => (one.len() == 8 && year(&one[..4])) || one.ends_with("00000"),
        // 04/2021, 2021-2022 and 1250000.00.
        [first, second] => year(first) || year(second) || (token.contains('.') && second.len() == 2),
        [first, _, third] => year(first) || year(third) || (first.len() <= 2 && third.len() <= 2),
        _ => false,
    }
}

/// Pairs of files whose most telling words overlap, with the words, keeping each file's closest few.
fn subject_pairs(files: &[TextFile<'_>]) -> Pairs {
    let counts: Vec<HashMap<String, usize>> = files
        .iter()
        .map(|file| {
            let mut counts = HashMap::new();
            for word in file.text.split(|c: char| !c.is_alphabetic()) {
                if (4..=30).contains(&word.chars().count()) {
                    *counts.entry(word.to_lowercase()).or_insert(0) += 1;
                }
            }
            counts
        })
        .collect();
    let mut spread: HashMap<&str, usize> = HashMap::new();
    for word in counts.iter().flat_map(HashMap::keys) {
        *spread.entry(word).or_insert(0) += 1;
    }
    // A word in many files is the language or the trade, not a subject.
    let common = (files.len() / 8).max(3);
    let mut holders: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (index, words) in counts.iter().enumerate() {
        let mut telling: Vec<(f64, &str)> = words
            .iter()
            .filter(|(word, _)| (2..=common).contains(&spread[word.as_str()]))
            .map(|(word, &count)| {
                let rarity = ((files.len() + 1) as f64 / spread[word.as_str()] as f64).ln();
                (count as f64 * rarity, word.as_str())
            })
            .collect();
        telling.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        for (_, word) in telling.into_iter().take(TERMS_PER_FILE) {
            holders.entry(word).or_default().push(index);
        }
    }
    let mut pairs = Pairs::new();
    for (word, members) in holders {
        for (at, &first) in members.iter().enumerate() {
            for &second in &members[at + 1..] {
                pairs.entry((first, second)).or_default().push(word.to_owned());
            }
        }
    }
    pairs.retain(|_, shared| shared.len() >= SHARED_TERMS);
    let mut closest: Vec<Vec<((usize, usize), usize)>> = vec![Vec::new(); files.len()];
    for (&pair, shared) in &pairs {
        closest[pair.0].push((pair, shared.len()));
        closest[pair.1].push((pair, shared.len()));
    }
    let mut kept = HashSet::new();
    for neighbours in &mut closest {
        neighbours.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        kept.extend(neighbours.iter().take(SUBJECT_NEIGHBOURS).map(|(pair, _)| *pair));
    }
    pairs.retain(|pair, _| kept.contains(pair));
    pairs
}

/// A title without its extension, numbers, dates and copy marks.
pub(crate) fn title_stem(title: &str) -> String {
    let name = match title.rsplit_once('.') {
        Some((name, extension)) if extension.len() <= 5 => name,
        _ => title,
    };
    name.to_lowercase()
        .split(|c: char| !c.is_alphabetic())
        .filter(|word| word.chars().count() > 1 && !VERSION_MARKS.contains(word))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file<'a>(id: &'a str, title: &'a str, text: &'a str) -> TextFile<'a> {
        TextFile {
            id,
            title,
            folder: None,
            text,
        }
    }

    #[test]
    fn files_are_linked_by_what_they_share_and_say_why() {
        let files = [
            file(
                "a",
                "Contrat 2021.pdf",
                "Dossier 7503012345 du 12/04/2021, tel 06 12 34 56 78.",
            ),
            file(
                "b",
                "Attestation.pdf",
                "Votre numéro : 7503012345 (reçu le 12/04/2021).",
            ),
            file("c", "Contrat 2022 final.pdf", "Rien de commun, 1250000.00 euros."),
        ];
        let edges = text_relations(&files);
        let found: Vec<_> = edges
            .iter()
            .map(|edge| {
                (
                    edge.kind,
                    edge.source.as_str(),
                    edge.target.as_str(),
                    edge.reason.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                (KnowledgeEdgeKind::Reference, "a", "b", Some("Both quote 7503012345")),
                (
                    KnowledgeEdgeKind::Version,
                    "a",
                    "c",
                    Some("Same name, apart from version, date or copy marks")
                ),
            ]
        );
        assert_eq!(
            references("tel 06 12 34 56 78 le 2021-04-12"),
            [("0612345678".to_owned(), "06 12 34 56 78".to_owned())]
        );
    }
}
