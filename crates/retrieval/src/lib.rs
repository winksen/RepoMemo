use std::collections::HashMap;

use anyhow::{bail, Result};
use repomemo_domain::{ArtifactType, SearchRequest, SearchResult};
use repomemo_storage::StorageEngine;

mod pattern;
mod query;
mod signals;
pub mod words;

pub use pattern::path_matches;

#[derive(Debug, Clone)]
pub struct RetrievalService {
    storage: StorageEngine,
}

impl RetrievalService {
    pub fn new(storage: StorageEngine) -> Self {
        Self { storage }
    }

    pub async fn search(&self, request: SearchRequest) -> Result<Vec<SearchResult>> {
        let mut found = self.keyword_search(request, KeywordMode::AllTerms).await?;
        self.locate(&mut found).await;
        Ok(found)
    }

    /// Says where each passage is in its file. A search that cannot be told still answers.
    async fn locate(&self, results: &mut [SearchResult]) {
        let ids: Vec<String> = results.iter().map(|result| result.chunk_id.clone()).collect();
        if let Ok(places) = self.storage.chunk_locators(&ids).await {
            for result in results {
                result.locator = places.get(&result.chunk_id).cloned();
            }
        }
    }

    async fn keyword_search(&self, request: SearchRequest, mode: KeywordMode) -> Result<Vec<SearchResult>> {
        if request.workspace_id.trim().is_empty() {
            bail!("Workspace id is required.");
        }
        let languages = self.storage.word_languages(&request.workspace_id).await?;
        let request = SearchRequest {
            query: self.with_other_names(&request.workspace_id, &request.query).await?,
            ..request
        };
        let fts_query = match mode {
            KeywordMode::AllTerms | KeywordMode::AllTermsThenAny => prepare_fts_query(&request.query, &languages),
            KeywordMode::AnyTerm => prepare_question_fts_query(&request.query, &languages),
        };
        let strict = match fts_query {
            Some(fts_query) => self.storage.search_chunks(&request, &fts_query).await?,
            None => Vec::new(),
        };
        if mode != KeywordMode::AllTermsThenAny || strict.len() >= BROADEN_BELOW {
            return Ok(strict);
        }
        // Too few passages carry every word (often a question with filler words): add those carrying any meaningful word,
        // after the strict ones, so the strict matches keep their place.
        let Some(broad_query) = prepare_question_fts_query(&request.query, &languages) else {
            return Ok(strict);
        };
        let broad = self.storage.search_chunks(&request, &broad_query).await?;
        let mut merged = strict;
        for hit in broad {
            if !merged.iter().any(|existing| existing.chunk_id == hit.chunk_id) {
                merged.push(hit);
            }
        }
        Ok(merged)
    }

    /// Keyword search, merged with nearest-neighbour search when a query
    /// embedding is given. Returns whether semantic results took part.
    ///
    /// The two lists are fused by rank (reciprocal rank fusion) because bm25
    /// and cosine scores live on unrelated scales. Each list is fetched deeper
    /// than the limit so a passage found by both can climb past one found by
    /// only one. The fused score is scaled to 0–1, where 1 means first in both.
    pub async fn hybrid_search(
        &self,
        request: SearchRequest,
        mode: KeywordMode,
        query_embedding: Option<(&str, &[f32])>,
        profile: &RankingProfile,
    ) -> Result<(Vec<SearchResult>, bool)> {
        let mut request = request;
        if let Some(rarest) = self.rarest_words(&request.workspace_id, &request.query).await? {
            request.query = rarest;
        }
        let limit = request.limit.unwrap_or(12).clamp(1, 100);
        let deep = SearchRequest {
            // The page shows each file once, so it needs more passages.
            limit: Some(if mode == KeywordMode::AllTerms {
                100
            } else {
                (limit * 3).min(100)
            }),
            ..request.clone()
        };
        let keyword = self.keyword_search(deep.clone(), mode).await?;
        let semantic = match query_embedding {
            Some((model, vector)) => self.storage.search_chunks_by_embedding(&deep, model, vector).await?,
            None => Vec::new(),
        };
        let used_embeddings = !semantic.is_empty();
        // A few words may be a name: a file's title or path, or a symbol (V0.11.286). A longer question is not.
        let asked = query::read(&deep.query, &[]);
        let names = if asked.said.split_whitespace().count() <= NAME_WORDS {
            let named = SearchRequest {
                query: asked.said.clone(),
                ..deep
            };
            self.storage.search_chunks_by_name(&named).await.unwrap_or_default()
        } else {
            Vec::new()
        };
        let semantic = self.obeying(&asked, semantic).await?;
        let names = self.obeying(&asked, names).await?;
        let profile = profile.in_a_search(!names.is_empty());
        let mut fused = fuse_with_names(keyword, semantic, names);
        self.rank(&request.workspace_id, &profile, &mut fused).await;
        self.keep_one_per_thread(&mut fused).await;
        self.lower_code_around(&request.query, &mut fused).await;
        self.weigh_standing(&request.workspace_id, &mut fused).await;
        let ids: Vec<String> = fused.iter().map(|result| result.chunk_id.clone()).collect();
        let texts = self.storage.chunk_texts(&ids).await.unwrap_or_default();
        signals::raise_near(&request.query, &texts, &mut fused);
        // Two passages that say the same are both wanted from the file that was asked for.
        if request.artifact_ids.is_empty() {
            self.locate(&mut fused).await;
            fused = signals::fold_copies(fused, &texts);
        }
        if mode == KeywordMode::AllTerms && request.artifact_ids.is_empty() {
            fused = signals::several_folders(signals::one_per_file(fused));
        }
        if mode == KeywordMode::AllTermsThenAny {
            fused = cap_passages_per_file(fused, limit as usize);
        }
        fused.truncate(limit as usize);
        self.locate(&mut fused).await;
        Ok((fused, used_embeddings))
    }
}

/// What ranks a test under the code it tests, and what ranks generated, minified and vendored code under all that people wrote.
const TEST_FACTOR: f64 = 0.7;
const GENERATED_FACTOR: f64 = 0.1;

/// Whether a file tests other code, by its name or folder (V0.14.70).
pub fn is_test_code(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let stem = name.split_once('.').map_or(name, |(stem, _)| stem);
    let lower = name.to_ascii_lowercase();
    let in_tests = folders.split('/').any(|folder| {
        ["test", "tests", "__tests__", "spec", "specs", "e2e"].contains(&folder.to_ascii_lowercase().as_str())
    });
    in_tests
        || lower.starts_with("test_")
        || [".test.", ".spec.", "_test.", "_spec.", ".tests."]
            .iter()
            .any(|mark| lower.contains(mark))
        || stem.ends_with("Test")
        || stem.ends_with("Tests")
}

/// Whether a file was brought in or squeezed by a program, by its name or folder.
fn is_vendored_code(path: &str) -> bool {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let mut parts = path.split('/').rev();
    let name = parts.next().unwrap_or_default();
    [".min.js", ".min.css", ".map"].iter().any(|end| name.ends_with(end))
        || parts.any(|folder| ["vendor", "node_modules", "third_party"].contains(&folder))
}

impl RetrievalService {
    /// Puts tests under the code they test, and generated or vendored code last (V0.14.70). Nothing is hidden, and a search
    /// that asks for tests keeps them where they are.
    async fn lower_code_around(&self, query: &str, results: &mut [SearchResult]) {
        let is_code = |result: &&SearchResult| result.artifact_type == ArtifactType::CodeFile;
        let ids: Vec<String> = results
            .iter()
            .filter(is_code)
            .map(|result| result.artifact_id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        let generated = self.storage.generated_files(&ids).await.unwrap_or_default();
        let query = query.to_lowercase();
        let wants_tests = query.contains("test") || query.contains("spec");
        for result in results
            .iter_mut()
            .filter(|result| result.artifact_type == ArtifactType::CodeFile)
        {
            if generated.contains(&result.artifact_id) || is_vendored_code(&result.path) {
                result.score *= GENERATED_FACTOR;
                result.reasons.push("Generated or vendored code".to_owned());
            } else if !wants_tests && is_test_code(&result.path) {
                result.score *= TEST_FACTOR;
                result.reasons.push("A test".to_owned());
            }
        }
        results.sort_by(|left, right| right.score.total_cmp(&left.score));
    }

    /// The words a longer query is searched with (V0.14.89): the rarest the workspace holds, as they stand in it. Nothing for a
    /// query that is short enough, or that says how it wants to be read.
    pub async fn rarest_words(&self, workspace_id: &str, query: &str) -> Result<Option<String>> {
        let mut words: Vec<&str> = Vec::new();
        for word in query::plain_words(query).unwrap_or_default() {
            let known = |other: &&str| other.eq_ignore_ascii_case(word);
            if !STOPWORDS.contains(&word.to_lowercase().as_str()) && !words.iter().any(known) && words.len() < LOOKED_UP
            {
                words.push(word);
            }
        }
        if words.len() <= query::MOST_OF_ALL {
            return Ok(None);
        }
        let languages = self.storage.word_languages(workspace_id).await?;
        let asked = |word: &&str| words::query_parts(&[word], &languages, 1, |_| false).pop();
        let (words, asked): (Vec<&str>, Vec<String>) =
            words.iter().filter_map(|word| Some((*word, asked(word)?))).unzip();
        let counts = self.storage.passages_with(workspace_id, &asked).await?;
        let mut held: Vec<(i64, usize)> = counts.into_iter().zip(0..).filter(|(count, _)| *count > 0).collect();
        held.sort();
        held.truncate(query::MOST_OF_ALL);
        held.sort_by_key(|(_, at)| *at);
        let rarest: Vec<&str> = held.into_iter().map(|(_, at)| words[at]).collect();
        Ok((!rarest.is_empty()).then(|| rarest.join(" ")))
    }

    /// The query with each word the workspace does not hold replaced by the nearest one it does (V0.14.90).
    pub async fn corrected(&self, workspace_id: &str, query: &str) -> Result<Option<String>> {
        let mut typed = query::plain_words(query).unwrap_or_default();
        typed.truncate(query::MOST_OF_ALL);
        let languages = self.storage.word_languages(workspace_id).await?;
        let (mut meant, mut changed) = (Vec::new(), false);
        for word in typed {
            let asked = words::query_parts(&[word], &languages, 1, |_| false);
            let counts = self.storage.passages_with(workspace_id, &asked).await?;
            if counts != [0] {
                meant.push(word.to_owned());
                continue;
            }
            let Some(nearest) = self.storage.nearest_word(workspace_id, &words::plain(word)).await? else {
                return Ok(None);
            };
            changed = true;
            meant.push(nearest);
        }
        Ok(changed.then(|| meant.join(" ")))
    }

    /// The query with the other names an approved term has in the glossary (V0.14.91).
    async fn with_other_names(&self, workspace_id: &str, query: &str) -> Result<String> {
        let terms = self.storage.list_glossary(workspace_id, true).await?;
        let names = terms.into_iter().filter(|term| !term.synonyms.is_empty());
        let names: Vec<Vec<String>> = names.map(|term| [vec![term.term], term.synonyms].concat()).collect();
        Ok(query::with_other_names(query, &names))
    }

    /// How a query is read in this workspace (V0.14.100).
    pub async fn reading(&self, workspace_id: &str, query: &str) -> Result<repomemo_domain::SearchReading> {
        let (words, phrases, left_out) = query::read_parts(query);
        let named = self.with_other_names(workspace_id, query).await?;
        Ok(repomemo_domain::SearchReading {
            words,
            phrases,
            left_out,
            with_other_names: (named != query).then_some(named),
            languages: self.storage.word_languages(workspace_id).await?,
        })
    }

    /// The results of another search that hold what the query has in quotes (V0.14.84) and not what it leaves out (V0.14.85).
    async fn obeying(&self, asked: &query::Asked, mut results: Vec<SearchResult>) -> Result<Vec<SearchResult>> {
        let ids: Vec<&String> = results.iter().map(|result| &result.chunk_id).collect();
        if let Some(held) = asked.held.as_ref().filter(|_| !ids.is_empty()) {
            let holding = self.storage.passages_holding(&ids, held).await?;
            results.retain(|result| holding.contains(&result.chunk_id));
        }
        let ids: Vec<&String> = results.iter().map(|result| &result.chunk_id).collect();
        if let Some(left_out) = asked.left_out.as_ref().filter(|_| !ids.is_empty()) {
            let holding = self.storage.passages_holding(&ids, left_out).await?;
            results.retain(|result| !holding.contains(&result.chunk_id));
        }
        Ok(results)
    }

    /// Keeps the best message of each mail thread; the others are on its page (V0.14.35).
    async fn keep_one_per_thread(&self, results: &mut Vec<SearchResult>) {
        let is_mail = |path: &str| {
            [".eml", ".msg"]
                .iter()
                .any(|end| path.to_ascii_lowercase().ends_with(end))
        };
        let mails = results.iter().filter(|result| is_mail(&result.path));
        let ids: Vec<String> = mails.map(|result| result.artifact_id.clone()).collect();
        let Ok(threads) = self.storage.mail_threads(&ids).await else {
            return;
        };
        let mut shown: HashMap<&String, String> = HashMap::new();
        results.retain(|result| {
            let Some(thread) = threads.get(&result.artifact_id) else {
                return true;
            };
            *shown.entry(thread).or_insert_with(|| result.artifact_id.clone()) == result.artifact_id
        });
    }

    /// Weighs the results by the workspace's ranking profile. Evidence a person marked verified ranks a little above
    /// equally relevant passages: the boost is small enough that a clearly better match still wins.
    async fn rank(&self, workspace_id: &str, profile: &RankingProfile, results: &mut [SearchResult]) {
        if results.is_empty() || profile.is_neutral() {
            return;
        }
        let mut facts = RankingFacts::default();
        if profile.reads_lifecycle() {
            let Ok(states) = self.storage.workspace_lifecycle_states(workspace_id).await else {
                return;
            };
            facts.lifecycle = states
                .into_iter()
                .map(|(artifact_id, (status, _))| (artifact_id, status))
                .collect();
        }
        if profile.reads_labels() {
            let Ok(labels) = self.storage.workspace_artifact_labels(workspace_id).await else {
                return;
            };
            for (artifact_id, _, name) in labels {
                facts.labels.entry(artifact_id).or_default().push(name);
            }
        }
        if profile.reads_ages() {
            let mut ids: Vec<String> = results.iter().map(|result| result.artifact_id.clone()).collect();
            ids.sort();
            ids.dedup();
            let Ok(times) = self.storage.artifact_updated_times(workspace_id, &ids).await else {
                return;
            };
            let now = chrono::Utc::now();
            facts.age_days = times
                .into_iter()
                .filter_map(|(artifact_id, updated_at)| {
                    let changed = chrono::DateTime::parse_from_rfc3339(&updated_at).ok()?;
                    Some((
                        artifact_id,
                        (now - changed.with_timezone(&chrono::Utc)).num_seconds().max(0) as f64 / 86_400.0,
                    ))
                })
                .collect();
        }
        apply_profile(results, profile, &facts);
    }
}

/// One rule of how search results are weighed once they are found.
#[derive(Debug, Clone, PartialEq)]
pub enum RankingRule {
    /// Passages of files in a lifecycle state (`verified`) have their score multiplied by `factor`.
    Lifecycle { status: String, factor: f64 },
    /// Passages of one kind of evidence (V0.2.179).
    ArtifactType { artifact_type: ArtifactType, factor: f64 },
    /// Passages of one kind of document, as the ledger's file types name them: `pdf`, `word`, `markdown`…
    DocumentKind { kind: String, factor: f64 },
    /// Passages of files whose path a folder pattern matches ([`path_matches`]).
    Path { pattern: String, factor: f64 },
    /// Passages of files that carry a label, named in lower case (V0.11.290).
    Label { name: String, factor: f64 },
    /// Recent evidence (V0.2.180): a file changed just now gets `max_factor`, and the preference halves every
    /// `half_life_days` until it is 1. A file whose age is not known gets 1.
    Recency { half_life_days: f64, max_factor: f64 },
}

impl RankingRule {
    /// Whether the rule can never change a score.
    fn is_neutral(&self) -> bool {
        match self {
            RankingRule::Lifecycle { factor, .. }
            | RankingRule::ArtifactType { factor, .. }
            | RankingRule::DocumentKind { factor, .. }
            | RankingRule::Path { factor, .. }
            | RankingRule::Label { factor, .. } => *factor == 1.0,
            RankingRule::Recency { max_factor, .. } => *max_factor == 1.0,
        }
    }

    /// What the rule makes of one passage: its factor if it matches, otherwise 1.
    fn weigh(&self, result: &SearchResult, facts: &RankingFacts) -> f64 {
        let (matches, factor) = match self {
            RankingRule::Lifecycle { status, factor } => {
                (facts.lifecycle.get(&result.artifact_id) == Some(status), *factor)
            }
            RankingRule::ArtifactType { artifact_type, factor } => (result.artifact_type == *artifact_type, *factor),
            RankingRule::DocumentKind { kind, factor } => {
                (document_kind(&result.artifact_type, &result.path) == kind, *factor)
            }
            RankingRule::Path { pattern, factor } => (path_matches(pattern, &result.path), *factor),
            RankingRule::Label { name, factor } => (
                facts
                    .labels
                    .get(&result.artifact_id)
                    .is_some_and(|names| names.contains(name)),
                *factor,
            ),
            RankingRule::Recency {
                half_life_days,
                max_factor,
            } => match facts.age_days.get(&result.artifact_id) {
                Some(age) => return recency_factor(*age, *half_life_days, *max_factor),
                None => (false, 1.0),
            },
        };
        if matches {
            factor
        } else {
            1.0
        }
    }
}

/// The preference for recent evidence: `max_factor` for a file changed just now, halving the part above 1 every
/// `half_life_days`. With a half-life of 90 days and a maximum of 1.2, a month-old file gets 1.16 and a year-old one 1.01.
pub fn recency_factor(age_days: f64, half_life_days: f64, max_factor: f64) -> f64 {
    if half_life_days <= 0.0 {
        return 1.0;
    }
    1.0 + (max_factor - 1.0) * 0.5_f64.powf(age_days.max(0.0) / half_life_days)
}

/// The product of the factors that match one passage is held between this and its inverse, so a pile of boosts
/// cannot bury a clearly better match (V0.2.179).
pub const MAX_PRODUCT: f64 = 1.5;

/// How much of its factor a template's preference has in a search. A place at the top of the results is worth 1.6%: a factor of 1.15
/// taken whole passed nine better matches, and with this it decides between results that are as good.
const PREFERENCE: f64 = 0.1;

/// The kind of document a passage comes from, by the names the evidence ledger's file-type filter uses: a document
/// format by its extension first, then the evidence's own type, and plain text is whatever is left.
pub fn document_kind(artifact_type: &ArtifactType, path: &str) -> &'static str {
    if *artifact_type == ArtifactType::Repository {
        return "repository";
    }
    let extension = path.rsplit('.').next().map(str::to_ascii_lowercase).unwrap_or_default();
    match extension.as_str() {
        "doc" | "docx" | "odt" | "rtf" => return "word",
        "xlsx" | "xlsm" | "xls" | "csv" | "tsv" | "ods" => return "excel",
        "pptx" | "ppt" | "odp" => return "powerpoint",
        "pdf" => return "pdf",
        "one" => return "onenote",
        "eml" | "msg" => return "email",
        _ => {}
    }
    match artifact_type {
        ArtifactType::Image => "image",
        ArtifactType::CodeFile => "code",
        ArtifactType::Note => "note",
        ArtifactType::MarkdownDoc => "markdown",
        _ => "text",
    }
}

/// How a workspace weighs its search results (V0.2.178): a list of rules, each a factor for what it matches. The
/// product of the factors that match a passage multiplies its score, then scores are rescaled to at most 1. The
/// profile of a workspace on `general` is the one rule that has always been there: verified evidence ranks 10 % higher.
#[derive(Debug, Clone, PartialEq)]
pub struct RankingProfile {
    rules: Vec<RankingRule>,
}

impl RankingProfile {
    /// The ranking every workspace had before templates.
    pub fn general() -> Self {
        Self::with_verified(VERIFIED_BOOST)
    }

    /// Verified evidence by `factor`, and nothing else.
    pub fn with_verified(factor: f64) -> Self {
        Self {
            rules: vec![RankingRule::Lifecycle {
                status: "verified".to_owned(),
                factor,
            }],
        }
    }

    /// Adds a boost for one kind of evidence.
    pub fn boost_type(mut self, artifact_type: ArtifactType, factor: f64) -> Self {
        self.rules.push(RankingRule::ArtifactType { artifact_type, factor });
        self
    }

    /// Adds a boost for one kind of document.
    pub fn boost_document_kind(mut self, kind: &str, factor: f64) -> Self {
        self.rules.push(RankingRule::DocumentKind {
            kind: kind.to_owned(),
            factor,
        });
        self
    }

    /// Adds a boost for the files that carry a label.
    pub fn boost_label(mut self, name: &str, factor: f64) -> Self {
        self.rules.push(RankingRule::Label {
            name: name.trim().to_lowercase(),
            factor,
        });
        self
    }

    /// Prefers recent evidence: see [`RankingRule::Recency`].
    pub fn prefer_recent(mut self, half_life_days: f64, max_factor: f64) -> Self {
        self.rules.push(RankingRule::Recency {
            half_life_days,
            max_factor,
        });
        self
    }

    /// Adds a boost for the files a folder pattern matches.
    pub fn boost_path(mut self, pattern: &str, factor: f64) -> Self {
        self.rules.push(RankingRule::Path {
            pattern: pattern.to_owned(),
            factor,
        });
        self
    }

    pub fn rules(&self) -> &[RankingRule] {
        &self.rules
    }

    /// The factor given to verified evidence, if the profile has that rule.
    pub fn verified_factor(&self) -> Option<f64> {
        self.rules.iter().find_map(|rule| match rule {
            RankingRule::Lifecycle { status, factor } if status == "verified" => Some(*factor),
            _ => None,
        })
    }

    /// True when no rule can change a score, so the results need no second look.
    pub fn is_neutral(&self) -> bool {
        self.rules.iter().all(RankingRule::is_neutral)
    }

    /// The profile as it weighs what a search found (V0.14.98): what the template prefers has [`PREFERENCE`] of its factor, and none
    /// where a file was asked for by its name.
    fn in_a_search(&self, by_name: bool) -> Self {
        let mut rules = self.rules.clone();
        if by_name {
            rules.retain(|rule| matches!(rule, RankingRule::Lifecycle { .. }));
        }
        for rule in &mut rules {
            match rule {
                RankingRule::Lifecycle { .. } => {}
                RankingRule::ArtifactType { factor, .. }
                | RankingRule::DocumentKind { factor, .. }
                | RankingRule::Path { factor, .. }
                | RankingRule::Label { factor, .. }
                | RankingRule::Recency { max_factor: factor, .. } => *factor = factor.powf(PREFERENCE),
            }
        }
        Self { rules }
    }

    fn reads_lifecycle(&self) -> bool {
        self.rules
            .iter()
            .any(|rule| matches!(rule, RankingRule::Lifecycle { .. }))
    }

    fn reads_labels(&self) -> bool {
        self.rules.iter().any(|rule| matches!(rule, RankingRule::Label { .. }))
    }

    fn reads_ages(&self) -> bool {
        self.rules
            .iter()
            .any(|rule| matches!(rule, RankingRule::Recency { .. }))
    }

    /// Whether the profile has any rule at all (the usual one included).
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// What the rules make of one passage: the product of the factors of the rules it matches, held between
    /// [`MAX_PRODUCT`] and its inverse.
    fn multiplier(&self, result: &SearchResult, facts: &RankingFacts) -> f64 {
        let product: f64 = self.rules.iter().map(|rule| rule.weigh(result, facts)).product();
        product.clamp(1.0 / MAX_PRODUCT, MAX_PRODUCT)
    }
}

impl Default for RankingProfile {
    fn default() -> Self {
        Self::general()
    }
}

/// What the rules look at for the files in a result list.
#[derive(Debug, Default)]
pub struct RankingFacts {
    /// Artifact id to its lifecycle status, for files whose lifecycle was ever set.
    pub lifecycle: HashMap<String, String>,
    /// Artifact id to how many days ago the file was last changed (V0.2.180).
    pub age_days: HashMap<String, f64>,
    /// Artifact id to the names of its labels, in lower case.
    pub labels: HashMap<String, Vec<String>>,
}

/// Multiplies the score of each passage by what the profile makes of it, then rescales so no score passes 1 and the
/// order of the rest is kept. A list the profile does not touch is left as it was.
pub fn apply_profile(results: &mut [SearchResult], profile: &RankingProfile, facts: &RankingFacts) {
    let multipliers: Vec<f64> = results.iter().map(|result| profile.multiplier(result, facts)).collect();
    if multipliers.iter().all(|multiplier| *multiplier == 1.0) {
        return;
    }
    for (result, multiplier) in results.iter_mut().zip(multipliers) {
        result.score *= multiplier;
        if multiplier != 1.0 {
            result
                .reasons
                .push(format!("The template's ranking: × {multiplier:.2}"));
        }
    }
    let best = results.iter().map(|result| result.score).fold(1.0_f64, f64::max);
    for result in results.iter_mut() {
        result.score /= best;
    }
    results.sort_by(|left, right| right.score.total_cmp(&left.score));
}

/// How much a verified file's passages are favoured (10 %).
pub const VERIFIED_BOOST: f64 = 1.1;

/// Smoothing constant of reciprocal rank fusion; 60 is the usual choice and
/// keeps a single top rank from dominating agreement between the lists.
const RRF_K: f64 = 60.0;

/// Merges ranked lists into one ordered by the sum of `1 / (k + rank)`. A
/// passage found by keyword search keeps its highlighted snippet.
pub fn fuse_by_rank(keyword: Vec<SearchResult>, semantic: Vec<SearchResult>) -> Vec<SearchResult> {
    fuse_with_names(keyword, semantic, Vec::new())
}

/// The most words a query may have to be looked up as a name too.
const NAME_WORDS: usize = 3;

/// [`fuse_by_rank`] with a third list: the files whose names hold the query, exact before prefix before the rest.
pub fn fuse_with_names(
    keyword: Vec<SearchResult>,
    semantic: Vec<SearchResult>,
    names: Vec<SearchResult>,
) -> Vec<SearchResult> {
    let lists = usize::from(!keyword.is_empty()) + usize::from(!semantic.is_empty()) + usize::from(!names.is_empty());
    let best = lists.max(1) as f64 / (RRF_K + 1.0);
    let mut fused: Vec<SearchResult> = Vec::new();
    for list in [keyword, semantic, names] {
        for (rank, mut result) in list.into_iter().enumerate() {
            let contribution = 1.0 / (RRF_K + rank as f64 + 1.0);
            let list = match result.match_kind.as_str() {
                "semantic" => "by meaning",
                "name" => "by name",
                _ => "by its words",
            };
            let reason = format!("Number {} {list}", rank + 1);
            match fused.iter_mut().find(|item| item.chunk_id == result.chunk_id) {
                Some(existing) => {
                    existing.score += contribution;
                    existing.reasons.push(reason);
                    if existing.match_kind == "keyword" && result.match_kind == "semantic" {
                        existing.match_kind = "keyword_and_semantic".to_owned();
                    }
                }
                None => {
                    result.score = contribution;
                    result.reasons.push(reason);
                    fused.push(result);
                }
            }
        }
    }
    for result in &mut fused {
        result.score = (result.score / best).clamp(0.0, 1.0);
    }
    fused.sort_by(|left, right| right.score.total_cmp(&left.score));
    fused
}

/// The most different words of a long question that are looked up to find the rarest.
const LOOKED_UP: usize = 64;

/// How keyword search treats the words of a query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordMode {
    /// Every word must appear: precise, for typed search terms.
    AllTerms,
    /// Any meaningful word may appear, ranked by bm25 so passages matching
    /// more and rarer words come first: for natural-language questions, whose
    /// filler words would otherwise rule out every passage.
    AnyTerm,
    /// Every word first; when fewer than [`BROADEN_BELOW`] passages carry them all, the passages that carry any
    /// meaningful word follow. For a model that writes a question where it meant search terms.
    AllTermsThenAny,
}

/// The most passages one file may take of a model's result list while other files wait.
const PASSAGES_PER_FILE: usize = 3;

/// Keeps at most [`PASSAGES_PER_FILE`] passages of each file among the first `limit`, so one long file whose passages all match does
/// not take every place. The passages left out follow only if places remain; the order is the ranked one.
fn cap_passages_per_file(ranked: Vec<SearchResult>, limit: usize) -> Vec<SearchResult> {
    if ranked.len() <= PASSAGES_PER_FILE {
        return ranked;
    }
    let mut taken = std::collections::HashMap::<String, usize>::new();
    let mut keep = vec![false; ranked.len()];
    let mut kept = 0;
    for (index, hit) in ranked.iter().enumerate() {
        let count = taken.entry(hit.artifact_id.clone()).or_default();
        if *count < PASSAGES_PER_FILE && kept < limit {
            *count += 1;
            keep[index] = true;
            kept += 1;
        }
    }
    for flag in keep.iter_mut() {
        if kept >= limit {
            break;
        }
        if !*flag {
            *flag = true;
            kept += 1;
        }
    }
    ranked
        .into_iter()
        .zip(keep)
        .filter_map(|(hit, wanted)| wanted.then_some(hit))
        .collect()
}

/// Fewer passages than this with every word of a query make an [`KeywordMode::AllTermsThenAny`] search broaden.
const BROADEN_BELOW: usize = 3;

/// A search for all of its words as the keyword index reads it, in the languages whose word endings the workspace knows.
pub fn prepare_fts_query(query: &str, languages: &[String]) -> Option<String> {
    query::read(query, languages).all
}

/// The words of a search without its signs, for a search by meaning.
pub fn said(query: &str) -> String {
    query::read(query, &[]).said
}

/// Common English and French words that carry no topic, dropped from
/// questions before an any-word search.
const STOPWORDS: &[&str] = &[
    "a", "about", "an", "and", "are", "as", "at", "be", "by", "can", "could", "did", "do", "does", "for", "from",
    "has", "have", "how", "i", "in", "is", "it", "its", "me", "my", "of", "on", "or", "our", "should", "tell", "that",
    "the", "their", "there", "this", "to", "was", "we", "were", "what", "when", "where", "which", "who", "why", "will",
    "with", "would", "you", "au", "aux", "avec", "ce", "ces", "comment", "dans", "de", "des", "du", "elle", "en",
    "est", "et", "il", "la", "le", "les", "leur", "mon", "ne", "nous", "ou", "où", "par", "pas", "pour", "pourquoi",
    "quand", "que", "quel", "quelle", "qui", "sa", "se", "son", "sont", "sur", "un", "une", "vous",
];

/// A search for any of its words that carry a meaning.
pub fn prepare_question_fts_query(query: &str, languages: &[String]) -> Option<String> {
    query::read(query, languages).any
}

#[cfg(test)]
mod tests {
    use super::{fuse_by_rank, prepare_fts_query, prepare_question_fts_query};

    #[test]
    fn questions_search_for_any_meaningful_word() {
        assert_eq!(
            prepare_question_fts_query("How do uploads fail over 10 MiB?", &[]),
            Some("\"uploads\"* OR \"fail\"* OR \"over\"* OR (\"qqn10mb\" OR (\"10\"* AND \"MiB\"*))".to_owned())
        );
        assert_eq!(
            prepare_question_fts_query("Pourquoi les envois échouent ?", &[]),
            Some("\"envois\"* OR \"échouent\"*".to_owned())
        );
        assert_eq!(prepare_question_fts_query("what is it?", &[]), None);
    }
    use repomemo_domain::{ArtifactType, SearchResult};

    fn hit(chunk_id: &str) -> SearchResult {
        SearchResult {
            locator: None,
            reasons: Vec::new(),
            copies: Vec::new(),
            more_in_file: 0,
            artifact_id: "a".to_owned(),
            chunk_id: chunk_id.to_owned(),
            status: None,
            title: chunk_id.to_owned(),
            path: chunk_id.to_owned(),
            artifact_type: ArtifactType::MarkdownDoc,
            language: None,
            snippet: String::new(),
            start_line: None,
            end_line: None,
            score: 99.0,
            source_name: "s".to_owned(),
            match_kind: "keyword".to_owned(),
            commit: None,
            last_author: None,
            last_changed_at: None,
        }
    }

    #[test]
    fn one_file_cannot_take_every_place_of_a_models_list() {
        let ranked = ["a", "a", "a", "a", "a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(index, file)| {
                let mut found = hit(&format!("chunk-{index}"));
                found.artifact_id = (*file).to_owned();
                found
            })
            .collect::<Vec<_>>();
        let capped = super::cap_passages_per_file(ranked, 5);
        let ids = capped.iter().map(|found| found.chunk_id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids, ["chunk-0", "chunk-1", "chunk-2", "chunk-5", "chunk-6"]);
    }

    #[test]
    fn fusion_prefers_passages_found_by_both_lists() {
        let fused = fuse_by_rank(
            vec![hit("keyword-only"), hit("both")],
            vec![
                SearchResult {
                    match_kind: "semantic".to_owned(),
                    ..hit("semantic-only")
                },
                SearchResult {
                    match_kind: "semantic".to_owned(),
                    ..hit("both")
                },
            ],
        );
        let order = fused.iter().map(|result| result.chunk_id.as_str()).collect::<Vec<_>>();
        assert_eq!(order[0], "both");
        assert_eq!(order.len(), 3);
        assert_eq!(fused[0].match_kind, "keyword_and_semantic");
        assert_eq!(fused[1].match_kind, "keyword");
        assert_eq!(fused[2].match_kind, "semantic");
        assert!(fused.iter().all(|result| (0.0..=1.0).contains(&result.score)));
    }

    #[test]
    fn fusion_of_one_list_keeps_its_order_and_scales_to_one() {
        let fused = fuse_by_rank(vec![hit("first"), hit("second")], Vec::new());
        assert_eq!(fused[0].chunk_id, "first");
        assert!((fused[0].score - 1.0).abs() < 1e-9);
    }

    #[test]
    fn creates_safe_prefix_query_for_multiple_terms() {
        assert_eq!(
            prepare_fts_query("artifact search", &[]),
            Some("\"artifact\"* AND \"search\"*".to_owned())
        );
    }

    #[test]
    fn strips_fts_operators_and_empty_input() {
        // `OR` stands between two words: alone it asks for nothing.
        assert_eq!(prepare_fts_query(" OR *** ", &[]), None);
        assert_eq!(prepare_fts_query(" -- ", &[]), None);
        // Inner punctuation splits the word into a phrase, as the index tokenizer splits it.
        assert_eq!(
            prepare_fts_query("user.service v2.3", &[]),
            Some("\"user service\"* AND \"v2 3\"*".to_owned())
        );
        assert_eq!(
            prepare_fts_query("multi-tenant", &[]),
            Some("\"multi tenant\"*".to_owned())
        );
    }

    fn result(artifact: &str, chunk: &str, score: f64) -> SearchResult {
        SearchResult {
            artifact_id: artifact.to_owned(),
            score,
            ..hit(chunk)
        }
    }

    /// The facts of a workspace whose listed files are verified.
    fn verified(artifacts: &[&str]) -> super::RankingFacts {
        super::RankingFacts {
            lifecycle: artifacts
                .iter()
                .map(|artifact| ((*artifact).to_owned(), "verified".to_owned()))
                .collect(),
            ..Default::default()
        }
    }

    fn scores(results: &[SearchResult]) -> Vec<(String, f64)> {
        results.iter().map(|r| (r.chunk_id.clone(), r.score)).collect()
    }

    #[test]
    fn verified_passages_get_a_small_boost_that_keeps_scores_within_one() {
        use super::{apply_profile, RankingProfile};
        let general = RankingProfile::general();
        // Close scores: the verified file moves ahead.
        let mut close = vec![result("plain", "p", 0.80), result("checked", "v", 0.76)];
        apply_profile(&mut close, &general, &verified(&["checked"]));
        assert_eq!(close[0].chunk_id, "v");
        assert!(close.iter().all(|r| r.score <= 1.0));
        // A clearly better unverified match still wins.
        let mut far = vec![result("plain", "p", 1.0), result("checked", "v", 0.5)];
        apply_profile(&mut far, &general, &verified(&["checked"]));
        assert_eq!(far[0].chunk_id, "p");
        // Nothing verified: untouched.
        let mut none = vec![result("plain", "p", 0.4)];
        apply_profile(&mut none, &general, &verified(&[]));
        assert_eq!(none[0].score, 0.4);
    }

    /// V0.2.178: a workspace on General ranks exactly as V0.2.162 did. The expected figures below are what
    /// V0.2.162's `apply_verified_boost` (verified x 1.1, rescale to at most 1, sort) made of the same lists.
    #[test]
    fn general_ranks_exactly_as_before() {
        use super::{apply_profile, RankingProfile};
        let general = RankingProfile::general();
        assert_eq!(general.verified_factor(), Some(super::VERIFIED_BOOST));
        assert_eq!(super::VERIFIED_BOOST, 1.1);
        let close = [("plain", "p", 0.80), ("checked", "v", 0.76), ("other", "o", 0.40)];
        let mut results: Vec<SearchResult> = close.iter().map(|(a, c, s)| result(a, c, *s)).collect();
        apply_profile(&mut results, &general, &verified(&["checked"]));
        let expected = [("v", 0.76 * 1.1), ("p", 0.80), ("o", 0.40)];
        for ((chunk, score), (want_chunk, want)) in scores(&results).iter().zip(expected) {
            assert_eq!(chunk, want_chunk);
            assert!((score - want).abs() < 1e-12, "{chunk}: {score} against {want}");
        }
        // A list led by a perfect score is rescaled by what the boost made of it.
        let mut led = vec![result("checked", "v", 1.0), result("plain", "p", 0.9)];
        apply_profile(&mut led, &general, &verified(&["checked"]));
        assert_eq!(led[0].chunk_id, "v");
        assert!((led[0].score - 1.0).abs() < 1e-12 && (led[1].score - 0.9 / 1.1).abs() < 1e-12);
        // The same list with the rule left out is untouched, and so is an empty one.
        let mut same = vec![result("plain", "p", 0.9), result("checked", "v", 0.8)];
        apply_profile(&mut same, &RankingProfile::with_verified(1.0), &verified(&["checked"]));
        assert_eq!(scores(&same), vec![("p".to_owned(), 0.9), ("v".to_owned(), 0.8)]);
        apply_profile(&mut [], &general, &verified(&["checked"]));
    }

    #[test]
    fn a_template_with_another_verified_factor_changes_the_order_and_the_scores() {
        use super::{apply_profile, RankingProfile};
        let list = || vec![result("plain", "p", 0.80), result("checked", "v", 0.72)];
        // At the usual 1.1 the verified passage is still behind (0.72 x 1.1 = 0.792 against 0.80).
        let mut usual = list();
        apply_profile(&mut usual, &RankingProfile::general(), &verified(&["checked"]));
        assert_eq!(usual[0].chunk_id, "p");
        // At 1.15 (Operations, Knowledge base) it moves ahead (0.828).
        let mut operations = list();
        apply_profile(
            &mut operations,
            &RankingProfile::with_verified(1.15),
            &verified(&["checked"]),
        );
        assert_eq!(operations[0].chunk_id, "v");
        assert!((operations[0].score - 0.72 * 1.15).abs() < 1e-12);
        // Below 1 it ranks verified evidence a little lower.
        let mut lower = vec![result("checked", "v", 0.80), result("plain", "p", 0.78)];
        apply_profile(&mut lower, &RankingProfile::with_verified(0.9), &verified(&["checked"]));
        assert_eq!(lower[0].chunk_id, "p");
        // The bounds a template may use (0.8 to 1.3) never let a clearly better match lose.
        let mut clear = vec![result("plain", "p", 1.0), result("checked", "v", 0.6)];
        apply_profile(&mut clear, &RankingProfile::with_verified(1.3), &verified(&["checked"]));
        assert_eq!(clear[0].chunk_id, "p");
    }

    fn typed(artifact: &str, chunk: &str, score: f64, artifact_type: ArtifactType, path: &str) -> SearchResult {
        SearchResult {
            artifact_id: artifact.to_owned(),
            score,
            artifact_type,
            path: path.to_owned(),
            ..hit(chunk)
        }
    }

    #[test]
    fn evidence_of_the_kinds_a_template_cares_about_ranks_a_little_higher() {
        use super::{apply_profile, RankingFacts, RankingProfile};
        // Operations: a runbook outranks an equally good match from a note.
        let operations = RankingProfile::with_verified(1.15)
            .boost_type(ArtifactType::Runbook, 1.2)
            .boost_type(ArtifactType::Incident, 1.2);
        let mut equal = vec![
            typed("n", "note", 0.90, ArtifactType::Note, "notes/today.md"),
            typed("r", "runbook", 0.90, ArtifactType::Runbook, "runbooks/restart.md"),
        ];
        apply_profile(&mut equal, &operations, &RankingFacts::default());
        assert_eq!(equal[0].chunk_id, "runbook");
        assert!((equal[0].score - 1.0).abs() < 1e-12, "rescaled so the best is 1");
        // A far better note still wins.
        let mut far = vec![
            typed("r", "runbook", 0.60, ArtifactType::Runbook, "runbooks/restart.md"),
            typed("n", "note", 1.00, ArtifactType::Note, "notes/today.md"),
        ];
        apply_profile(&mut far, &operations, &RankingFacts::default());
        assert_eq!(far[0].chunk_id, "note");
    }

    #[test]
    fn a_document_kind_and_a_folder_pattern_boost_what_they_match() {
        use super::{apply_profile, RankingFacts, RankingProfile};
        let profile = RankingProfile::with_verified(1.0)
            .boost_document_kind("pdf", 1.2)
            .boost_path("docs/adr/**", 1.2);
        let mut results = vec![
            typed("a", "plain", 0.80, ArtifactType::File, "misc/plain.txt"),
            typed("b", "pdf", 0.70, ArtifactType::File, "contracts/Lease.PDF"),
            typed("c", "adr", 0.69, ArtifactType::MarkdownDoc, "payments/docs/adr/0003.md"),
        ];
        apply_profile(&mut results, &profile, &RankingFacts::default());
        assert_eq!(
            results.iter().map(|r| r.chunk_id.as_str()).collect::<Vec<_>>(),
            ["pdf", "adr", "plain"]
        );
        assert!((results[0].score - 0.84).abs() < 1e-12 && (results[1].score - 0.828).abs() < 1e-12);
    }

    #[test]
    fn the_product_of_all_the_factors_that_match_is_held_to_one_and_a_half() {
        use super::{apply_profile, RankingFacts, RankingProfile, MAX_PRODUCT};
        assert_eq!(MAX_PRODUCT, 1.5);
        // Sixteen rules that all match one passage, each 1.3: 1.3^16 is far above 1.5.
        let mut profile = RankingProfile::with_verified(1.0);
        for _ in 0..16 {
            profile = profile.boost_type(ArtifactType::Runbook, 1.3);
        }
        assert_eq!(profile.rules().len(), 17);
        let mut results = vec![
            typed("a", "boosted", 0.50, ArtifactType::Runbook, "r.md"),
            typed("b", "other", 0.74, ArtifactType::Note, "n.md"),
        ];
        apply_profile(&mut results, &profile, &RankingFacts::default());
        // 0.50 x 1.5 = 0.75 beats 0.74, and no more than that: the cap, not the pile, decides.
        assert_eq!(results[0].chunk_id, "boosted");
        assert!((results[0].score - 0.75).abs() < 1e-12);
        let mut clear = vec![
            typed("a", "boosted", 0.50, ArtifactType::Runbook, "r.md"),
            typed("b", "other", 0.80, ArtifactType::Note, "n.md"),
        ];
        apply_profile(&mut clear, &profile, &RankingFacts::default());
        assert_eq!(clear[0].chunk_id, "other", "a clearly better match still wins");
        // The same holds downwards: sixteen 0.8s do not bury a passage below two thirds.
        let mut lowered = RankingProfile::with_verified(1.0);
        for _ in 0..16 {
            lowered = lowered.boost_type(ArtifactType::Note, 0.8);
        }
        let mut sunk = vec![
            typed("a", "note", 0.90, ArtifactType::Note, "n.md"),
            typed("b", "other", 0.58, ArtifactType::File, "o.txt"),
        ];
        apply_profile(&mut sunk, &lowered, &RankingFacts::default());
        assert!((sunk.iter().find(|r| r.chunk_id == "note").unwrap().score - 0.60).abs() < 1e-12);
    }

    #[test]
    fn rules_that_stack_multiply_and_the_general_profile_adds_nothing() {
        use super::{apply_profile, RankingFacts, RankingProfile};
        let profile = RankingProfile::with_verified(1.1).boost_type(ArtifactType::Runbook, 1.2);
        let mut facts = RankingFacts::default();
        facts.lifecycle.insert("r".to_owned(), "verified".to_owned());
        let mut results = vec![
            typed("r", "both", 0.60, ArtifactType::Runbook, "r.md"),
            typed("p", "plain", 0.70, ArtifactType::File, "p.txt"),
        ];
        apply_profile(&mut results, &profile, &facts);
        assert_eq!(results[0].chunk_id, "both");
        assert!((results[0].score - 0.60 * 1.1 * 1.2).abs() < 1e-12);
        assert!(RankingProfile::general().rules().len() == 1 && !RankingProfile::general().is_empty());
    }

    #[test]
    fn the_kind_of_document_follows_the_ledgers_own_rules() {
        use super::document_kind;
        assert_eq!(document_kind(&ArtifactType::File, "contracts/Lease.PDF"), "pdf");
        assert_eq!(document_kind(&ArtifactType::File, "a/budget.xlsx"), "excel");
        assert_eq!(document_kind(&ArtifactType::File, "a/deck.pptx"), "powerpoint");
        assert_eq!(document_kind(&ArtifactType::File, "a/memo.docx"), "word");
        assert_eq!(document_kind(&ArtifactType::File, "a/mail.eml"), "email");
        assert_eq!(document_kind(&ArtifactType::File, "a/notes.one"), "onenote");
        assert_eq!(document_kind(&ArtifactType::MarkdownDoc, "docs/guide.md"), "markdown");
        assert_eq!(document_kind(&ArtifactType::Note, "notes/idea"), "note");
        assert_eq!(document_kind(&ArtifactType::CodeFile, "src/lib.rs"), "code");
        assert_eq!(document_kind(&ArtifactType::Image, "img/logo.png"), "image");
        assert_eq!(document_kind(&ArtifactType::Repository, "payments"), "repository");
        assert_eq!(document_kind(&ArtifactType::File, "notes.txt"), "text");
        assert_eq!(document_kind(&ArtifactType::Runbook, "runbooks/restart.md"), "text");
        // A document format wins over the evidence's own type, as in the ledger.
        assert_eq!(document_kind(&ArtifactType::Decision, "decisions/0001.docx"), "word");
    }

    fn aged(days: &[(&str, f64)]) -> super::RankingFacts {
        super::RankingFacts {
            age_days: days
                .iter()
                .map(|(artifact, age)| ((*artifact).to_owned(), *age))
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn the_preference_for_recent_evidence_halves_with_the_half_life_and_never_goes_below_one() {
        use super::recency_factor;
        assert!(
            (recency_factor(0.0, 90.0, 1.2) - 1.2).abs() < 1e-12,
            "changed just now gets the maximum"
        );
        assert!(
            (recency_factor(90.0, 90.0, 1.2) - 1.1).abs() < 1e-12,
            "one half-life: half of the nudge"
        );
        assert!((recency_factor(180.0, 90.0, 1.2) - 1.05).abs() < 1e-12);
        let month = recency_factor(30.0, 90.0, 1.2);
        let year = recency_factor(365.0, 90.0, 1.2);
        assert!(
            (month - 1.159).abs() < 0.001 && (year - 1.012).abs() < 0.001,
            "{month} {year}"
        );
        assert!(year > 1.0 && recency_factor(100_000.0, 90.0, 1.2) >= 1.0);
        assert_eq!(
            recency_factor(-5.0, 90.0, 1.2),
            1.2,
            "a clock in the past is a file changed just now"
        );
        assert_eq!(recency_factor(10.0, 0.0, 1.2), 1.0, "no half-life, no preference");
    }

    #[test]
    fn a_month_old_runbook_edges_out_a_year_old_one_of_equal_relevance_and_nothing_changes_with_the_rule_off() {
        use super::{apply_profile, RankingProfile};
        let list = || {
            vec![
                typed("old", "year", 0.90, ArtifactType::Runbook, "runbooks/a.md"),
                typed("new", "month", 0.90, ArtifactType::Runbook, "runbooks/b.md"),
            ]
        };
        let facts = aged(&[("old", 365.0), ("new", 30.0)]);
        let mut preferred = list();
        apply_profile(
            &mut preferred,
            &RankingProfile::with_verified(1.0).prefer_recent(90.0, 1.2),
            &facts,
        );
        assert_eq!(preferred[0].chunk_id, "month");
        assert!(preferred[0].score > preferred[1].score);
        // The rule off: untouched, the order they came in.
        let mut off = list();
        apply_profile(&mut off, &RankingProfile::with_verified(1.0), &facts);
        assert_eq!(
            off.iter().map(|r| r.chunk_id.as_str()).collect::<Vec<_>>(),
            ["year", "month"]
        );
        assert!(RankingProfile::with_verified(1.0).prefer_recent(90.0, 1.0).is_neutral());
        // A far better old match still wins, and a file whose age is not known is not touched.
        let mut far = vec![
            typed("old", "year", 1.0, ArtifactType::Runbook, "a.md"),
            typed("new", "month", 0.7, ArtifactType::Runbook, "b.md"),
        ];
        apply_profile(
            &mut far,
            &RankingProfile::with_verified(1.0).prefer_recent(90.0, 1.2),
            &facts,
        );
        assert_eq!(far[0].chunk_id, "year");
        let mut unknown = vec![typed("x", "unknown", 0.5, ArtifactType::Note, "x.md")];
        apply_profile(
            &mut unknown,
            &RankingProfile::with_verified(1.0).prefer_recent(90.0, 1.2),
            &aged(&[]),
        );
        assert_eq!(unknown[0].score, 0.5);
    }

    #[test]
    fn a_profile_says_whether_it_changes_anything() {
        use super::{RankingProfile, RankingRule};
        assert!(!RankingProfile::general().is_neutral());
        assert!(RankingProfile::with_verified(1.0).is_neutral());
        assert_eq!(RankingProfile::default(), RankingProfile::general());
        assert_eq!(RankingProfile::general().rules().len(), 1);
        assert!(matches!(
            RankingProfile::general().rules()[0],
            RankingRule::Lifecycle { .. }
        ));
        assert_eq!(RankingProfile::with_verified(1.15).verified_factor(), Some(1.15));
    }
}
