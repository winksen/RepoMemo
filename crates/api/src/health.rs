//! Workspace Health: deterministic checks over what is already stored —
//! file versions, content hashes, indexed symbols, lifecycle states, index
//! failures and embeddings. Nothing here calls an AI provider, and every
//! finding carries the facts it was raised from.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::Result;
use repomemo_domain::{
    ArtifactSummary, ArtifactType, HealthAction, HealthDetector, HealthDetectorStats, HealthEvidence, HealthFile,
    HealthFinding, HealthSeverity, WorkspaceHealth,
};
use repomemo_storage::ChunkMention;

use crate::knowledge_map::folded_repository_files;
use crate::meaning::Comparison;
use crate::RepoMemoCore;

/// Full-text lookups one health check may run, across all detectors.
/// A removed name, the passage that names it and its position.
type MentionedName = (String, ChunkMention, usize);

const MAX_MENTION_QUERIES: usize = 200;
const MENTIONS_PER_QUERY: i64 = 200;
const EVIDENCE_PER_FINDING: usize = 4;
const EXCERPT_CHARS: usize = 220;
/// Shorter symbol names are too likely to be ordinary words.
const MIN_SYMBOL_LEN: usize = 4;
/// Shorter file names (`a.md`) match too much prose to be trusted.
const MIN_FILENAME_LEN: usize = 5;
/// Below this many embedded files there is no distribution to judge
/// "unconnected" against.
const UNCONNECTED_MIN_FILES: usize = 8;
/// Pairwise similarity is quadratic; past this the check is skipped.
const UNCONNECTED_MAX_FILES: usize = 2_000;
/// When more than this share of files is unconnected, the workspace is just
/// varied, and listing them would be noise rather than a signal.
const UNCONNECTED_MAX_SHARE: f64 = 0.15;

/// Which checks run in a workspace and in what order their findings are listed (V0.2.181): its template's choice, or
/// the seven checks Health has always run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthPlan {
    detectors: Vec<HealthDetector>,
    /// For `stale_evidence` (V0.2.182): after how many days without a change or a verification evidence is stale.
    stale_after_days: Option<u32>,
}

impl HealthPlan {
    /// The plan of a template: the checks it names, in its order. A name this server does not know is skipped.
    pub fn from_ids(ids: &[String], stale_after_days: Option<u32>) -> Self {
        Self {
            detectors: ids.iter().filter_map(|id| HealthDetector::from_id(id)).collect(),
            stale_after_days,
        }
    }

    /// What a workspace without a template runs: the seven checks Health has always had, in the usual order.
    pub fn all() -> Self {
        Self {
            detectors: HealthDetector::DEFAULT.to_vec(),
            stale_after_days: None,
        }
    }

    pub fn detectors(&self) -> &[HealthDetector] {
        &self.detectors
    }

    pub fn runs(&self, detector: HealthDetector) -> bool {
        self.detectors.contains(&detector)
    }

    fn rank(&self, detector: HealthDetector) -> usize {
        self.detectors
            .iter()
            .position(|candidate| *candidate == detector)
            .unwrap_or(usize::MAX)
    }

    /// What a cached answer was made for: a change of plan must not be answered from the cache.
    pub fn cache_key(&self) -> String {
        let checks = self
            .detectors
            .iter()
            .map(|detector| detector.as_str())
            .collect::<Vec<_>>()
            .join(",");
        match self.stale_after_days {
            Some(days) => format!("{checks}@{days}"),
            None => checks,
        }
    }
}

impl RepoMemoCore {
    /// The checks that run in the workspace. If its template cannot be read every check runs: a template must never
    /// be the reason Health says nothing.
    pub async fn health_plan(&self, workspace_id: &str) -> HealthPlan {
        match self.effective_template(workspace_id).await {
            Ok(effective) => HealthPlan::from_ids(
                &effective.template.health_detectors(),
                effective.template.stale_after_days(),
            ),
            Err(_) => HealthPlan::all(),
        }
    }

    pub async fn workspace_health(&self, workspace_id: &str) -> Result<WorkspaceHealth> {
        let plan = self.health_plan(workspace_id).await;
        let artifacts = self.storage.list_artifacts(workspace_id).await?;
        let lifecycle = self.storage.workspace_lifecycle_states(workspace_id).await?;
        let retired = artifacts
            .iter()
            .filter(|artifact| {
                lifecycle
                    .get(&artifact.id)
                    .is_some_and(|(status, _)| matches!(status.as_str(), "outdated" | "superseded"))
            })
            .map(|artifact| artifact.id.clone())
            .collect::<HashSet<_>>();
        let live = artifacts
            .iter()
            .filter(|artifact| !retired.contains(&artifact.id))
            .collect::<Vec<_>>();
        let by_id = artifacts
            .iter()
            .map(|artifact| (artifact.id.as_str(), artifact))
            .collect::<HashMap<_, _>>();
        let mut versions = version_groups(&artifacts);
        let documents: Vec<&ArtifactSummary> = live
            .iter()
            .copied()
            .filter(|file| marked(&file.title).is_some())
            .collect();
        if !documents.is_empty() {
            let openings = self.storage.chunk_openings(workspace_id).await?;
            versions.extend(versions_by_name(&live, &openings));
        }
        // A repository's files are compared with the rest of the workspace as
        // one item: duplicates inside a repository, or between two copies of
        // the same code, are the repository's business, not the workspace's.
        let folded_into = folded_repository_files(&artifacts, &self.storage.repo_artifact_sources(workspace_id).await?);
        let live_items = live
            .iter()
            .copied()
            .filter(|artifact| !folded_into.contains_key(&artifact.id))
            .collect::<Vec<_>>();

        let mut budget = MAX_MENTION_QUERIES;
        let mut findings = Vec::new();
        // A check the template leaves out is not run; what was decided about its earlier findings stays recorded.
        if plan.runs(HealthDetector::OlderVersionActive) {
            findings.extend(older_versions(&versions, &retired));
        }
        if plan.runs(HealthDetector::DuplicateContent) {
            findings.extend(duplicates(&live_items));
        }
        if plan.runs(HealthDetector::RemovedSymbolMentioned) {
            findings.extend(
                self.removed_symbols(workspace_id, &versions, &retired, &by_id, &mut budget)
                    .await?,
            );
        }
        if plan.runs(HealthDetector::OutdatedEvidenceReferenced) {
            findings.extend(
                self.outdated_references(workspace_id, &artifacts, &lifecycle, &retired, &by_id, &mut budget)
                    .await?,
            );
        }
        if plan.runs(HealthDetector::BrokenLink) {
            let links = self.storage.workspace_links(workspace_id).await?;
            findings.extend(broken_links(&links, &artifacts, &retired));
        }
        if plan.runs(HealthDetector::StaleMemoryCitation) {
            findings.extend(self.stale_memory_citations(workspace_id, &by_id).await?);
        }
        if plan.runs(HealthDetector::IndexFailed) {
            findings.extend(self.index_failures(workspace_id, &retired, &by_id).await?);
        }
        if let (true, Some(days)) = (plan.runs(HealthDetector::StaleEvidence), plan.stale_after_days) {
            findings.extend(self.stale_evidence(workspace_id, &live_items, days).await?);
        }
        // Without the check there is nothing to say about similarity either.
        let similarity_available = if plan.runs(HealthDetector::Unconnected) {
            match self
                .unconnected(workspace_id, &artifacts, &live_items, &folded_into)
                .await?
            {
                Some(unconnected) => {
                    findings.extend(unconnected);
                    true
                }
                None => false,
            }
        } else {
            true
        };

        let actions = self.storage.list_health_actions(workspace_id).await?;
        let handled = actions
            .iter()
            .map(|(fingerprint, _, _)| fingerprint.as_str())
            .collect::<HashSet<_>>();
        findings.retain(|finding| !handled.contains(finding.fingerprint.as_str()));
        findings.sort_by(|a, b| {
            a.severity
                .cmp(&b.severity)
                .then_with(|| plan.rank(a.detector).cmp(&plan.rank(b.detector)))
                .then_with(|| a.title.cmp(&b.title))
        });

        let detectors = plan
            .detectors()
            .iter()
            .map(|&detector| {
                let recorded = actions.iter().filter(|(_, name, _)| name == detector.as_str());
                let dismissed_count = recorded
                    .clone()
                    .filter(|(_, _, action)| action == HealthAction::Dismiss.as_str())
                    .count() as i64;
                HealthDetectorStats {
                    detector,
                    open_count: findings.iter().filter(|f| f.detector == detector).count() as i64,
                    acted_count: recorded.count() as i64 - dismissed_count,
                    dismissed_count,
                }
            })
            .collect();

        Ok(WorkspaceHealth {
            findings,
            detectors,
            checked_file_count: live.len() as i64,
            similarity_available,
        })
    }

    /// Files nobody has changed or verified for `days` days (V0.2.182), the longest-untouched first. A repository's
    /// overview is not a document anyone edits, so it is left out.
    async fn stale_evidence(
        &self,
        workspace_id: &str,
        live_items: &[&ArtifactSummary],
        days: u32,
    ) -> Result<Vec<HealthFinding>> {
        let verified = self.storage.verified_times(workspace_id).await?;
        Ok(stale_files(live_items, &verified, days, chrono::Utc::now()))
    }

    /// Documents that still mention a symbol the latest version of a code
    /// file removed. Only symbols that no longer exist anywhere in the
    /// workspace count, so code that merely moved is not reported.
    async fn removed_symbols(
        &self,
        workspace_id: &str,
        versions: &[Vec<&ArtifactSummary>],
        retired: &HashSet<String>,
        by_id: &HashMap<&str, &ArtifactSummary>,
        budget: &mut usize,
    ) -> Result<Vec<HealthFinding>> {
        let mut symbols: HashMap<String, HashSet<String>> = HashMap::new();
        for (artifact_id, name) in self.storage.workspace_symbol_names(workspace_id).await? {
            symbols.entry(artifact_id).or_default().insert(name);
        }
        // Symbol name -> files in use that define it.
        let mut defined_in: HashMap<&str, Vec<&str>> = HashMap::new();
        for (artifact_id, names) in symbols.iter().filter(|(id, _)| !retired.contains(*id)) {
            for name in names {
                defined_in.entry(name.as_str()).or_default().push(artifact_id.as_str());
            }
        }
        let empty = HashSet::new();

        // (document, code file) -> removed names with the passages naming them.
        let mut mentions: BTreeMap<(String, String), Vec<MentionedName>> = BTreeMap::new();
        for group in versions {
            let [.., previous, latest] = group.as_slice() else {
                continue;
            };
            if retired.contains(&latest.id) || latest.indexed_at.is_none() || previous.indexed_at.is_none() {
                continue;
            }
            let before = symbols.get(&previous.id).unwrap_or(&empty);
            let after = symbols.get(&latest.id).unwrap_or(&empty);
            let group_ids = group
                .iter()
                .map(|artifact| artifact.id.as_str())
                .collect::<HashSet<_>>();
            let defined_elsewhere = |name: &str| {
                defined_in
                    .get(name)
                    .is_some_and(|ids| ids.iter().any(|id| !group_ids.contains(id)))
            };
            let removed = before
                .iter()
                .filter(|name| !after.contains(*name) && !defined_elsewhere(name))
                .filter(|name| is_identifier(name) && name.chars().count() >= MIN_SYMBOL_LEN)
                .collect::<BTreeSet<_>>();
            for name in removed {
                if *budget == 0 {
                    break;
                }
                *budget -= 1;
                let Ok(found) = self
                    .storage
                    .chunks_matching(workspace_id, &fts_phrase(name), MENTIONS_PER_QUERY)
                    .await
                else {
                    continue;
                };
                for mention in found {
                    let Some(document) = by_id.get(mention.artifact_id.as_str()) else {
                        continue;
                    };
                    if retired.contains(&document.id)
                        || group_ids.contains(document.id.as_str())
                        || matches!(document.artifact_type, ArtifactType::CodeFile | ArtifactType::Image)
                    {
                        continue;
                    }
                    if let Some(at) = find_identifier(&mention.text, name) {
                        mentions
                            .entry((document.id.clone(), latest.id.clone()))
                            .or_default()
                            .push((name.clone(), mention, at));
                    }
                }
            }
        }

        let mut findings = Vec::new();
        for ((document_id, code_id), found) in mentions {
            let (Some(document), Some(code)) = (by_id.get(document_id.as_str()), by_id.get(code_id.as_str())) else {
                continue;
            };
            let names = found.iter().map(|(name, _, _)| name.as_str()).collect::<BTreeSet<_>>();
            let listed = names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ");
            let them = if names.len() == 1 { "it" } else { "them" };
            findings.push(HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}:{}",
                    HealthDetector::RemovedSymbolMentioned.as_str(),
                    document.id,
                    code.id,
                    names.iter().copied().collect::<Vec<_>>().join(",")
                ),
                detector: HealthDetector::RemovedSymbolMentioned,
                severity: HealthSeverity::Warning,
                title: format!("{} mentions code removed from {}", document.title, code.path),
                detail: format!(
                    "The latest version of {} no longer defines {listed}, and nothing else in the workspace does. This document still refers to {them}, so it may describe code that is gone.",
                    code.path
                ),
                files: vec![health_file(document)],
                evidence: found
                    .iter()
                    .take(EVIDENCE_PER_FINDING)
                    .map(|(_, mention, at)| evidence(document, mention, *at))
                    .collect(),
                keep_artifact_id: None,
                actions: vec![HealthAction::NeedsReview, HealthAction::CreateTask, HealthAction::Dismiss],
            });
        }
        Ok(findings)
    }

    /// Files in use that name a file marked outdated or superseded. A name
    /// still carried by a file in use is skipped: the mention most likely
    /// means that one.
    async fn outdated_references(
        &self,
        workspace_id: &str,
        artifacts: &[ArtifactSummary],
        lifecycle: &HashMap<String, (String, Option<String>)>,
        retired: &HashSet<String>,
        by_id: &HashMap<&str, &ArtifactSummary>,
        budget: &mut usize,
    ) -> Result<Vec<HealthFinding>> {
        let live_names = artifacts
            .iter()
            .filter(|artifact| !retired.contains(&artifact.id))
            .map(|artifact| file_name(&artifact.path).to_lowercase())
            .collect::<HashSet<_>>();
        let mut targets: BTreeMap<String, Vec<&ArtifactSummary>> = BTreeMap::new();
        for artifact in artifacts.iter().filter(|artifact| retired.contains(&artifact.id)) {
            let name = file_name(&artifact.path);
            let key = name.to_lowercase();
            if name.chars().count() < MIN_FILENAME_LEN || !name.contains('.') || live_names.contains(&key) {
                continue;
            }
            targets.entry(name.to_owned()).or_default().push(artifact);
        }

        let mut referrers: BTreeMap<String, Vec<(&ArtifactSummary, ChunkMention, usize)>> = BTreeMap::new();
        for (name, retired_files) in &targets {
            if *budget == 0 {
                break;
            }
            *budget -= 1;
            let Ok(found) = self
                .storage
                .chunks_matching(workspace_id, &fts_phrase(name), MENTIONS_PER_QUERY)
                .await
            else {
                continue;
            };
            for mention in found {
                if retired.contains(&mention.artifact_id) || !by_id.contains_key(mention.artifact_id.as_str()) {
                    continue;
                }
                if let Some(at) = find_file_name(&mention.text, name) {
                    for target in retired_files {
                        referrers
                            .entry(mention.artifact_id.clone())
                            .or_default()
                            .push((target, mention.clone(), at));
                    }
                }
            }
        }

        let mut findings = Vec::new();
        for (document_id, found) in referrers {
            let Some(document) = by_id.get(document_id.as_str()) else {
                continue;
            };
            let mut target_ids = found
                .iter()
                .map(|(target, _, _)| target.id.as_str())
                .collect::<Vec<_>>();
            target_ids.sort_unstable();
            target_ids.dedup();
            let reasons = target_ids
                .iter()
                .filter_map(|id| by_id.get(id))
                .map(|target| {
                    let (status, replacement) = lifecycle.get(&target.id).cloned().unwrap_or_default();
                    let replaced = replacement
                        .as_deref()
                        .and_then(|id| by_id.get(id))
                        .map(|next| format!(", replaced by {}", next.title))
                        .unwrap_or_default();
                    format!("{} is marked {status}{replaced}", file_name(&target.path))
                })
                .collect::<Vec<_>>()
                .join("; ");
            let mut seen = HashSet::new();
            findings.push(HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}",
                    HealthDetector::OutdatedEvidenceReferenced.as_str(),
                    document.id,
                    target_ids.join(",")
                ),
                detector: HealthDetector::OutdatedEvidenceReferenced,
                severity: HealthSeverity::Warning,
                title: format!("{} points to outdated evidence", document.title),
                detail: format!("{reasons}. Review this file so it sends readers to current evidence."),
                files: vec![health_file(document)],
                evidence: found
                    .iter()
                    .filter(|(_, mention, _)| seen.insert(mention.chunk_id.clone()))
                    .take(EVIDENCE_PER_FINDING)
                    .map(|(_, mention, at)| evidence(document, mention, *at))
                    .collect(),
                keep_artifact_id: None,
                actions: vec![
                    HealthAction::NeedsReview,
                    HealthAction::CreateTask,
                    HealthAction::Dismiss,
                ],
            });
        }
        Ok(findings)
    }

    /// Memory cards whose cited passages changed or disappeared, or whose
    /// cited files were retired or updated since the card was written. The
    /// card is the thing to look at, so it is named in the title; the files
    /// are the evidence that moved.
    async fn stale_memory_citations(
        &self,
        workspace_id: &str,
        by_id: &HashMap<&str, &ArtifactSummary>,
    ) -> Result<Vec<HealthFinding>> {
        let reasons = self.storage.memory_review_reasons(workspace_id, None).await?;
        if reasons.is_empty() {
            return Ok(Vec::new());
        }
        let titles = self
            .storage
            .list_memory_cards(workspace_id)
            .await?
            .into_iter()
            .map(|card| (card.id, card.title))
            .collect::<HashMap<_, _>>();
        let replaced_decisions = self
            .storage
            .decision_statuses(workspace_id)
            .await?
            .into_iter()
            .filter(|(_, status)| status == "superseded")
            .map(|(id, _)| id)
            .collect::<HashSet<_>>();
        let mut findings = Vec::new();
        for (card_id, mut found) in reasons {
            let Some(title) = titles.get(&card_id) else {
                continue;
            };
            found.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.detail.cmp(&b.detail)));
            let mut artifact_ids = found
                .iter()
                .filter_map(|reason| reason.artifact_id.as_deref())
                .collect::<Vec<_>>();
            artifact_ids.sort_unstable();
            artifact_ids.dedup();
            let kinds = found.iter().map(|reason| reason.kind.as_str()).collect::<BTreeSet<_>>();
            findings.push(HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}:{}",
                    HealthDetector::StaleMemoryCitation.as_str(),
                    card_id,
                    kinds.iter().copied().collect::<Vec<_>>().join(","),
                    artifact_ids.join(",")
                ),
                detector: HealthDetector::StaleMemoryCitation,
                severity: HealthSeverity::Warning,
                title: if found.iter().any(|reason| {
                    reason
                        .artifact_id
                        .as_ref()
                        .is_some_and(|id| replaced_decisions.contains(id))
                }) {
                    format!("Memory card \"{title}\" cites a decision that was replaced")
                } else {
                    format!("Memory card \"{title}\" may be out of date")
                },
                detail: format!(
                    "{} Open the card to check what it says against its evidence, then edit or confirm it.",
                    found
                        .iter()
                        .map(|reason| reason.detail.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                files: artifact_ids
                    .iter()
                    .filter_map(|id| by_id.get(id).copied())
                    .map(health_file)
                    .collect(),
                evidence: Vec::new(),
                keep_artifact_id: None,
                actions: vec![HealthAction::CreateTask, HealthAction::Dismiss],
            });
        }
        Ok(findings)
    }

    async fn index_failures(
        &self,
        workspace_id: &str,
        retired: &HashSet<String>,
        by_id: &HashMap<&str, &ArtifactSummary>,
    ) -> Result<Vec<HealthFinding>> {
        let failures = self.storage.list_index_failures(workspace_id).await?;
        Ok(failures
            .into_iter()
            .filter(|failure| !retired.contains(&failure.artifact_id))
            .filter_map(|failure| {
                let artifact = by_id.get(failure.artifact_id.as_str())?;
                Some(HealthFinding {
                    fingerprint: format!("{}:{}", HealthDetector::IndexFailed.as_str(), artifact.id),
                    detector: HealthDetector::IndexFailed,
                    severity: HealthSeverity::Warning,
                    title: format!("{} could not be indexed", artifact.title),
                    detail: format!(
                        "Indexing stopped after {} attempt{}: {} Search, answers and the knowledge map cannot see this file until it is fixed or uploaded again.",
                        failure.attempts,
                        if failure.attempts == 1 { "" } else { "s" },
                        sentence(&failure.message)
                    ),
                    files: vec![health_file(artifact)],
                    evidence: Vec::new(),
                    keep_artifact_id: None,
                    actions: vec![HealthAction::CreateTask, HealthAction::MarkOutdated, HealthAction::Dismiss],
                })
            })
            .collect())
    }

    /// `None` when the workspace has no embedding provider.
    async fn unconnected(
        &self,
        workspace_id: &str,
        artifacts: &[ArtifactSummary],
        live: &[&ArtifactSummary],
        folded_into: &HashMap<String, String>,
    ) -> Result<Option<Vec<HealthFinding>>> {
        let Some(settings) = self.embedding_provider_for_workspace(workspace_id).await? else {
            return Ok(None);
        };
        let model = self.searching_model(workspace_id, &settings).await?;
        // Read only for the files written since the last request, and shared
        // with the knowledge map (see `meaning.rs`).
        let mut meanings = self.file_meanings(workspace_id, Some(&model), artifacts).await?;
        meanings.fold_repositories(folded_into);
        let files = meanings.files(live.iter().map(|artifact| artifact.id.as_str()));
        if files.len() < UNCONNECTED_MIN_FILES || files.len() > UNCONNECTED_MAX_FILES {
            return Ok(Some(Vec::new()));
        }

        let mut connected = HashSet::new();
        for edge in self.similarity_edges_cached(workspace_id, Comparison::Health, &files).0 {
            connected.insert(edge.source);
            connected.insert(edge.target);
        }
        for (_, _, artifact_id) in self.storage.memory_card_artifact_links(workspace_id).await? {
            connected.insert(folded_into.get(&artifact_id).cloned().unwrap_or(artifact_id));
        }
        let lonely = live
            .iter()
            .filter(|artifact| meanings.centroids.contains_key(&artifact.id) && !connected.contains(&artifact.id))
            .collect::<Vec<_>>();
        if lonely.len() as f64 > files.len() as f64 * UNCONNECTED_MAX_SHARE {
            return Ok(Some(Vec::new()));
        }

        Ok(Some(
            lonely
                .into_iter()
                .map(|artifact| HealthFinding {
                    fingerprint: format!("{}:{}", HealthDetector::Unconnected.as_str(), artifact.id),
                    detector: HealthDetector::Unconnected,
                    severity: HealthSeverity::Info,
                    title: format!("{} is not connected to other files", artifact.title),
                    detail: "Its content is not close in meaning to any other file here, and no memory card cites it. A one-off file can still be valuable; check that it belongs in this workspace.".to_owned(),
                    files: vec![health_file(artifact)],
                    evidence: Vec::new(),
                    keep_artifact_id: None,
                    actions: vec![HealthAction::CreateTask, HealthAction::Dismiss],
                })
                .collect(),
        ))
    }
}

/// Uploads of the same file (same source and path), oldest first. Groups
/// with a single version are left out.
fn version_groups(artifacts: &[ArtifactSummary]) -> Vec<Vec<&ArtifactSummary>> {
    let mut groups: BTreeMap<(&str, &str), Vec<&ArtifactSummary>> = BTreeMap::new();
    for artifact in artifacts {
        groups
            .entry((artifact.source_id.as_str(), artifact.path.as_str()))
            .or_default()
            .push(artifact);
    }
    groups
        .into_values()
        .filter(|group| group.len() > 1)
        .map(|mut group| {
            group.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.id.cmp(&b.id)));
            group
        })
        .collect()
}

/// What a title says of its version: its number, and whether it is a draft or the final one. Nothing for a title without such a
/// mark, since `Invoice 2` is not the second version of `Invoice 1`.
fn marked(title: &str) -> Option<(u32, i8)> {
    let name = title.rsplit_once('.').map_or(title, |(name, _)| name).to_lowercase();
    let words: Vec<&str> = name.split(|letter: char| !letter.is_alphanumeric()).collect();
    let number = |word: &str| word.parse::<u32>().ok();
    let mut found = None;
    for (at, word) in words.iter().enumerate() {
        let version = match *word {
            "v" | "version" | "rev" => words.get(at + 1).and_then(|next| number(next)),
            word => ["v", "rev"].iter().find_map(|mark| number(word.strip_prefix(mark)?)),
        };
        let stage = match *word {
            "final" | "finale" | "signed" | "signé" => 1,
            "draft" | "brouillon" | "old" => -1,
            _ => 0,
        };
        if version.is_some() || stage != 0 {
            let (known, before) = found.unwrap_or((0, 0));
            found = Some((version.unwrap_or(known), if stage == 0 { before } else { stage }));
        }
    }
    found
}

/// Documents of one name but for marks of their version, that also say much the same (V0.14.115): the newest last.
fn versions_by_name<'a>(
    live: &[&'a ArtifactSummary],
    openings: &HashMap<String, String>,
) -> Vec<Vec<&'a ArtifactSummary>> {
    let mut groups: BTreeMap<(String, String), Vec<&ArtifactSummary>> = BTreeMap::new();
    for file in live.iter().filter(|file| file.artifact_type != ArtifactType::CodeFile) {
        let extension = file.title.rsplit_once('.').map_or("", |(_, extension)| extension);
        let stem = crate::text_relations::title_stem(&file.title);
        let stem = stem
            .split(' ')
            .filter(|word| *word != "version")
            .collect::<Vec<_>>()
            .join(" ");
        if stem.chars().count() >= 4 {
            groups.entry((stem, extension.to_lowercase())).or_default().push(file);
        }
    }
    let words = |file: &ArtifactSummary| -> HashSet<String> {
        let text = openings.get(&file.id).map_or("", String::as_str);
        text.split(|letter: char| !letter.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let mut found = Vec::new();
    for mut group in groups.into_values() {
        if group.len() < 2 || group.iter().all(|file| marked(&file.title).is_none()) {
            continue;
        }
        group.sort_by_key(|file| {
            (
                marked(&file.title).unwrap_or_default(),
                file.updated_at.clone(),
                file.id.clone(),
            )
        });
        let latest = words(group[group.len() - 1]);
        group.retain(|file| {
            let other = words(file);
            let shared = latest.intersection(&other).count();
            shared * 2 >= latest.union(&other).count().max(1)
        });
        // Uploads of the same file are told apart already.
        if group.len() > 1 && group.iter().any(|file| file.path != group[0].path) {
            found.push(group);
        }
    }
    found
}

fn older_versions(versions: &[Vec<&ArtifactSummary>], retired: &HashSet<String>) -> Vec<HealthFinding> {
    versions
        .iter()
        .filter_map(|group| {
            let live = group
                .iter()
                .copied()
                .filter(|artifact| !retired.contains(&artifact.id))
                .collect::<Vec<_>>();
            let (latest, older) = live.split_last()?;
            if older.is_empty() {
                return None;
            }
            let mut ids = older.iter().map(|artifact| artifact.id.as_str()).collect::<Vec<_>>();
            ids.sort_unstable();
            Some(HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}",
                    HealthDetector::OlderVersionActive.as_str(),
                    latest.id,
                    ids.join(",")
                ),
                detector: HealthDetector::OlderVersionActive,
                severity: HealthSeverity::Warning,
                title: format!("Older versions of {} are still in use", latest.path),
                detail: format!(
                    "{} earlier version{} of this file {} still active next to the latest one, so readers cannot tell which copy is current. Superseding keeps them inspectable.",
                    older.len(),
                    if older.len() == 1 { "" } else { "s" },
                    if older.len() == 1 { "is" } else { "are" }
                ),
                files: live.iter().map(|artifact| health_file(artifact)).collect(),
                evidence: Vec::new(),
                keep_artifact_id: Some(latest.id.clone()),
                actions: vec![HealthAction::Supersede, HealthAction::Dismiss],
            })
        })
        .collect()
}

fn duplicates(live: &[&ArtifactSummary]) -> Vec<HealthFinding> {
    let mut groups: BTreeMap<&str, Vec<&ArtifactSummary>> = BTreeMap::new();
    for artifact in live {
        groups.entry(artifact.content_hash.as_str()).or_default().push(artifact);
    }
    groups
        .into_iter()
        .filter(|(_, group)| group.len() > 1)
        .map(|(hash, mut group)| {
            group.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.id.cmp(&b.id)));
            let mut ids = group.iter().map(|artifact| artifact.id.as_str()).collect::<Vec<_>>();
            ids.sort_unstable();
            HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}",
                    HealthDetector::DuplicateContent.as_str(),
                    hash,
                    ids.join(",")
                ),
                detector: HealthDetector::DuplicateContent,
                severity: HealthSeverity::Warning,
                title: format!("{} files have identical content", group.len()),
                detail: "These files are byte-for-byte the same. Keep one and mark the others superseded, so the workspace has a single copy to cite and maintain.".to_owned(),
                files: group.iter().map(|artifact| health_file(artifact)).collect(),
                evidence: Vec::new(),
                keep_artifact_id: Some(group[0].id.clone()),
                actions: vec![HealthAction::Supersede, HealthAction::Dismiss],
            }
        })
        .collect()
}

#[cfg(test)]
mod plan_tests {
    use std::collections::HashMap;

    use chrono::{Duration, TimeZone, Utc};
    use repomemo_domain::{ArtifactSummary, ArtifactType, HealthAction, HealthDetector};

    use super::{broken_links, marked, stale_files, versions_by_name, HealthPlan, MAX_STALE_FINDINGS};

    #[test]
    fn a_plan_runs_what_the_template_names_in_its_order_and_skips_what_it_does_not_know() {
        let plan = HealthPlan::from_ids(
            &[
                "outdated_evidence_referenced".to_owned(),
                "mind_reading".to_owned(),
                "index_failed".to_owned(),
            ],
            None,
        );
        assert_eq!(
            plan.detectors(),
            [HealthDetector::OutdatedEvidenceReferenced, HealthDetector::IndexFailed]
        );
        assert!(plan.runs(HealthDetector::IndexFailed) && !plan.runs(HealthDetector::RemovedSymbolMentioned));
        assert_eq!(plan.cache_key(), "outdated_evidence_referenced,index_failed");
        assert_eq!(plan.rank(HealthDetector::IndexFailed), 1);
        assert_eq!(plan.rank(HealthDetector::Unconnected), usize::MAX);
        // The seven checks Health has always had, in the usual order, are what a workspace without a template runs
        // (the check for stale evidence is not among them); the key tells plans apart, the days included.
        let all = HealthPlan::all();
        assert_eq!(all.detectors(), HealthDetector::DEFAULT);
        assert!(!all.runs(HealthDetector::StaleEvidence));
        assert_eq!(
            HealthPlan::from_ids(&repomemo_templates::DEFAULT_DETECTORS.map(str::to_owned), None),
            all
        );
        assert_ne!(all.cache_key(), plan.cache_key());
        let ninety = HealthPlan::from_ids(&["stale_evidence".to_owned()], Some(90));
        assert_eq!(ninety.cache_key(), "stale_evidence@90");
        assert_ne!(
            ninety.cache_key(),
            HealthPlan::from_ids(&["stale_evidence".to_owned()], Some(180)).cache_key()
        );
    }

    #[test]
    fn a_file_replaces_another_by_the_marks_of_its_name_when_they_say_the_same() {
        assert_eq!(marked("Contract_v2.docx"), Some((2, 0)));
        assert_eq!(marked("Contract version 3 final.docx"), Some((3, 1)));
        assert_eq!(marked("Contract draft.docx"), Some((0, -1)));
        assert_eq!(marked("Invoice 2.pdf"), None);
        let named = |id: &str, title: &str| {
            let mut file = file(id, ArtifactType::File, Utc::now());
            (file.title, file.path) = (title.to_owned(), title.to_owned());
            file
        };
        let files = [
            named("new", "Lease v2.docx"),
            named("old", "Lease.docx"),
            named("other", "Lease v3.pdf"),
            named("one", "Invoice 1.pdf"),
            named("two", "Invoice 2.pdf"),
            named("else", "Lease draft.docx"),
        ];
        let text = |id: &str, says: &str| (id.to_owned(), says.to_owned());
        let openings = HashMap::from([
            text("new", "The rent is 900 a month"),
            text("old", "The rent is 800 a month"),
            text("else", "Something quite different about boats"),
        ]);
        let live: Vec<_> = files.iter().collect();
        let found = versions_by_name(&live, &openings);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].iter().map(|file| file.id.as_str()).collect::<Vec<_>>(),
            ["old", "new"]
        );
    }

    fn file(id: &str, kind: ArtifactType, updated_at: chrono::DateTime<Utc>) -> ArtifactSummary {
        ArtifactSummary {
            id: id.to_owned(),
            workspace_id: "w".to_owned(),
            source_id: "s".to_owned(),
            source_name: "upload".to_owned(),
            artifact_type: kind,
            title: format!("Runbook {id}"),
            path: format!("runbooks/{id}.md"),
            content_hash: id.to_owned(),
            mime_type: None,
            language: None,
            size_bytes: 1,
            created_at: updated_at.to_rfc3339(),
            updated_at: updated_at.to_rfc3339(),
            indexed_at: None,
        }
    }

    #[test]
    fn a_link_to_nothing_or_to_a_retired_file_is_reported() {
        let now = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
        let artifacts = [
            file("guide", ArtifactType::MarkdownDoc, now),
            file("old", ArtifactType::MarkdownDoc, now),
        ];
        let retired = std::collections::HashSet::from(["old".to_owned()]);
        let link = |kind: &str, target: &str| ("guide".to_owned(), kind.to_owned(), target.to_owned());
        let fine = [link("path", "runbooks/guide.md"), link("name", "runbook guide")];
        assert!(broken_links(&fine, &artifacts, &retired).is_empty());

        let broken = [link("path", "runbooks/old.md"), link("path", "runbooks/gone.md")];
        let found = broken_links(&broken, &artifacts, &retired);
        assert_eq!(found.len(), 1, "one finding for the document");
        assert!(found[0].detail.contains("Runbook old is marked outdated or superseded"));
        assert!(found[0].detail.contains("runbooks/gone.md matches no file"));
    }

    #[test]
    fn evidence_is_stale_after_the_days_the_template_allows_and_not_before() {
        let now = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
        let ago = |days: i64| now - Duration::days(days);
        let files = [
            file("old", ArtifactType::Runbook, ago(91)),
            file("edge", ArtifactType::Runbook, ago(90)),
            file("fresh", ArtifactType::Runbook, ago(89)),
            file("older", ArtifactType::Runbook, ago(400)),
        ];
        let refs: Vec<&ArtifactSummary> = files.iter().collect();
        let found = stale_files(&refs, &HashMap::new(), 90, now);
        // Flagged at 91 days and not at 89 (nor at exactly 90), the longest-untouched first.
        assert_eq!(
            found
                .iter()
                .map(|f| f.files[0].artifact_id.as_str())
                .collect::<Vec<_>>(),
            ["older", "old"]
        );
        assert_eq!(found[1].fingerprint, "stale_evidence:old");
        assert_eq!(found[1].detector, HealthDetector::StaleEvidence);
        assert!(found[1].title.contains("91 days") && found[1].detail.contains("after 90"));
        // A finding is a normal one: it offers the existing actions and keeps no file by default.
        assert_eq!(
            found[1].actions,
            [
                HealthAction::NeedsReview,
                HealthAction::MarkOutdated,
                HealthAction::CreateTask,
                HealthAction::Dismiss
            ]
        );
        assert!(found[1].keep_artifact_id.is_none() && found[1].evidence.is_empty());
        // The limit is the template's: at 180 days only the oldest is stale; at 30 all four are.
        assert_eq!(stale_files(&refs, &HashMap::new(), 180, now).len(), 1);
        assert_eq!(stale_files(&refs, &HashMap::new(), 30, now).len(), 4);
    }

    #[test]
    fn evidence_marked_verified_within_the_limit_is_not_stale_and_a_repository_is_never_checked() {
        let now = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
        let ago = |days: i64| now - Duration::days(days);
        let files = [
            file("checked", ArtifactType::Runbook, ago(400)),
            file("long-ago", ArtifactType::Runbook, ago(400)),
            file("repository", ArtifactType::Repository, ago(400)),
        ];
        let refs: Vec<&ArtifactSummary> = files.iter().collect();
        let verified = HashMap::from([
            ("checked".to_owned(), ago(10).to_rfc3339()),
            ("long-ago".to_owned(), ago(200).to_rfc3339()),
        ]);
        let found = stale_files(&refs, &verified, 90, now);
        assert_eq!(
            found
                .iter()
                .map(|f| f.files[0].artifact_id.as_str())
                .collect::<Vec<_>>(),
            ["long-ago"]
        );
        assert!(
            found[0].title.contains("200 days"),
            "the age counts from the last verification: {}",
            found[0].title
        );
        // A time that cannot be read is left out rather than guessed.
        let mut broken = file("broken", ArtifactType::Runbook, ago(400));
        broken.updated_at = "not a date".to_owned();
        assert!(stale_files(&[&broken], &HashMap::new(), 90, now).is_empty());
    }

    #[test]
    fn a_report_lists_the_oldest_untouched_files_only() {
        let now = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
        let files: Vec<ArtifactSummary> = (0..MAX_STALE_FINDINGS + 25)
            .map(|n| {
                file(
                    &format!("f{n:04}"),
                    ArtifactType::Note,
                    now - Duration::days(100 + n as i64),
                )
            })
            .collect();
        let refs: Vec<&ArtifactSummary> = files.iter().collect();
        let found = stale_files(&refs, &HashMap::new(), 90, now);
        assert_eq!(found.len(), MAX_STALE_FINDINGS);
        assert_eq!(
            found[0].files[0].artifact_id,
            format!("f{:04}", MAX_STALE_FINDINGS + 24),
            "the oldest comes first"
        );
    }
}

/// How many untouched files one report lists: the oldest, so a workspace of old documents is not a wall of findings.
const MAX_STALE_FINDINGS: usize = 200;

/// The files whose last change, and last verification, are both more than `days` days before `now`. Pure, so the
/// edge (flagged at 91 days, not at 89 when the limit is 90) is a test and not an afternoon.
pub(crate) fn stale_files(
    files: &[&ArtifactSummary],
    verified: &HashMap<String, String>,
    days: u32,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<HealthFinding> {
    let age_in_days = |stamp: &str| {
        chrono::DateTime::parse_from_rfc3339(stamp)
            .ok()
            .map(|time| (now - time.with_timezone(&chrono::Utc)).num_days())
    };
    let mut stale: Vec<(i64, &ArtifactSummary)> = files
        .iter()
        .copied()
        .filter(|artifact| artifact.artifact_type != ArtifactType::Repository)
        .filter_map(|artifact| {
            let changed = age_in_days(&artifact.updated_at)?;
            let checked = verified.get(&artifact.id).and_then(|stamp| age_in_days(stamp));
            let age = checked.map_or(changed, |checked| changed.min(checked));
            (age > i64::from(days)).then_some((age, artifact))
        })
        .collect();
    stale.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(&b.1.title)));
    stale.truncate(MAX_STALE_FINDINGS);
    stale
        .into_iter()
        .map(|(age, artifact)| HealthFinding {
            fingerprint: format!("{}:{}", HealthDetector::StaleEvidence.as_str(), artifact.id),
            detector: HealthDetector::StaleEvidence,
            severity: HealthSeverity::Warning,
            title: format!("{} has not been touched for {age} days", artifact.title),
            detail: format!(
                "Nobody has changed it or marked it verified for {age} days, and this workspace treats evidence as stale after {days}. Open it to check that it still holds and mark it verified, or mark it outdated, ask for a review or make a task.",
            ),
            files: vec![health_file(artifact)],
            evidence: Vec::new(),
            keep_artifact_id: None,
            actions: vec![
                HealthAction::NeedsReview,
                HealthAction::MarkOutdated,
                HealthAction::CreateTask,
                HealthAction::Dismiss,
            ],
        })
        .collect()
}

/// The links of documents in use that lead nowhere: to no file at all, or only to files marked outdated or superseded.
/// One finding for each such document. A link matches a file as it does when backlinks are listed.
fn broken_links(
    links: &[(String, String, String)],
    artifacts: &[ArtifactSummary],
    retired: &HashSet<String>,
) -> Vec<HealthFinding> {
    let mut matching: HashMap<(&str, String), Vec<&ArtifactSummary>> = HashMap::new();
    for artifact in artifacts {
        let title = artifact.title.to_lowercase();
        let short = title.replace(".md", "");
        matching.entry(("id", artifact.id.clone())).or_default().push(artifact);
        matching
            .entry(("path", artifact.path.to_lowercase()))
            .or_default()
            .push(artifact);
        if short != title {
            matching.entry(("name", short)).or_default().push(artifact);
        }
        matching.entry(("name", title)).or_default().push(artifact);
    }
    let mut broken: BTreeMap<&str, Vec<(&str, String)>> = BTreeMap::new();
    for (from, kind, target) in links {
        // Most places an import can mean hold nothing.
        if retired.contains(from) || kind == "import" {
            continue;
        }
        let reason = match matching.get(&(kind.as_str(), target.clone())) {
            None if kind == "id" => "a link to a file that is no longer here".to_owned(),
            None => format!("the link to {target} matches no file"),
            Some(found) if found.iter().all(|file| retired.contains(&file.id)) => {
                format!("{} is marked outdated or superseded", found[0].title)
            }
            Some(_) => continue,
        };
        broken.entry(from).or_default().push((target, reason));
    }
    broken
        .into_iter()
        .filter_map(|(from, found)| {
            let document = artifacts.iter().find(|artifact| artifact.id == from)?;
            let targets = found.iter().map(|(target, _)| *target).collect::<Vec<_>>();
            let reasons = found
                .iter()
                .take(EVIDENCE_PER_FINDING)
                .map(|(_, reason)| reason.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            let more = found.len().saturating_sub(EVIDENCE_PER_FINDING);
            let more = if more > 0 {
                format!(", and {more} more")
            } else {
                String::new()
            };
            Some(HealthFinding {
                fingerprint: format!(
                    "{}:{}:{}",
                    HealthDetector::BrokenLink.as_str(),
                    document.id,
                    targets.join(",")
                ),
                detector: HealthDetector::BrokenLink,
                severity: HealthSeverity::Warning,
                title: format!("{} has links that lead nowhere", document.title),
                detail: format!(
                    "{}{more}. Open the file and point them at current evidence.",
                    sentence_start(&reasons)
                ),
                files: vec![health_file(document)],
                evidence: Vec::new(),
                keep_artifact_id: None,
                actions: vec![
                    HealthAction::NeedsReview,
                    HealthAction::CreateTask,
                    HealthAction::Dismiss,
                ],
            })
        })
        .collect()
}

fn sentence_start(text: &str) -> String {
    let mut characters = text.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

fn health_file(artifact: &ArtifactSummary) -> HealthFile {
    HealthFile {
        artifact_id: artifact.id.clone(),
        title: artifact.title.clone(),
        path: artifact.path.clone(),
        created_at: artifact.created_at.clone(),
    }
}

fn evidence(document: &ArtifactSummary, mention: &ChunkMention, at: usize) -> HealthEvidence {
    HealthEvidence {
        artifact_id: document.id.clone(),
        title: document.title.clone(),
        start_line: mention.start_line,
        end_line: mention.end_line,
        excerpt: excerpt(&mention.text, at),
    }
}

/// A full-text query matching `term` as a phrase.
fn fts_phrase(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '!', '?']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

fn is_identifier_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_identifier(name: &str) -> bool {
    name.chars().any(char::is_alphabetic) && name.chars().all(is_identifier_char)
}

/// Names unlikely to appear as plain words: snake_case, camelCase or with
/// digits. Others only count when written like code.
fn is_distinctive(name: &str) -> bool {
    name.contains('_') || name.chars().any(|c| c.is_ascii_digit()) || name.chars().skip(1).any(char::is_uppercase)
}

/// Byte offset of the first mention of `name` as a whole identifier that
/// is either distinctive or written like code (`name`, .name, name().
fn find_identifier(text: &str, name: &str) -> Option<usize> {
    text.match_indices(name).map(|(at, _)| at).find(|&at| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        if before.is_some_and(is_identifier_char) || after.is_some_and(is_identifier_char) {
            return false;
        }
        is_distinctive(name) || matches!(before, Some('`' | '.' | ':')) || matches!(after, Some('(' | '`'))
    })
}

/// Byte offset of the first mention of a file name, ignoring case, that is
/// not part of a longer name (`old-deploy.md` does not mention `deploy.md`).
fn find_file_name(text: &str, name: &str) -> Option<usize> {
    let lower_text = text.to_lowercase();
    let lower_name = name.to_lowercase();
    // Lowercasing can change byte lengths outside ASCII; only trust offsets
    // when it did not.
    if lower_text.len() != text.len() {
        return text.find(name);
    }
    lower_text.match_indices(&lower_name).map(|(at, _)| at).find(|&at| {
        let before = lower_text[..at].chars().next_back();
        let after = lower_text[at + lower_name.len()..].chars().next();
        let joins = |c: char| is_identifier_char(c) || c == '-';
        !before.is_some_and(|c| joins(c) || c == '.') && !after.is_some_and(joins)
    })
}

/// About `EXCERPT_CHARS` of text centred on byte offset `at`, on one line.
fn excerpt(text: &str, at: usize) -> String {
    let half = EXCERPT_CHARS / 2;
    let start = text[..at]
        .char_indices()
        .rev()
        .nth(half)
        .map(|(index, _)| index)
        .unwrap_or(0);
    let end = text[at..]
        .char_indices()
        .nth(half)
        .map(|(index, _)| at + index)
        .unwrap_or(text.len());
    let body = text[start..end].split_whitespace().collect::<Vec<_>>().join(" ");
    format!(
        "{}{body}{}",
        if start > 0 { "…" } else { "" },
        if end < text.len() { "…" } else { "" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_must_be_whole_and_look_like_code() {
        assert!(find_identifier("Call parse_config before start.", "parse_config").is_some());
        assert!(find_identifier("Call reparse_config instead.", "parse_config").is_none());
        assert!(find_identifier("We render the page.", "render").is_none());
        assert!(find_identifier("Then call `render` again.", "render").is_some());
        assert!(find_identifier("Then call render() again.", "render").is_some());
        assert!(find_identifier("Use the ConfigLoader.", "ConfigLoader").is_some());
    }

    #[test]
    fn file_names_must_not_be_part_of_longer_names() {
        assert!(find_file_name("See docs/Deploy.md for steps.", "deploy.md").is_some());
        assert!(find_file_name("See old-deploy.md for steps.", "deploy.md").is_none());
        assert!(find_file_name("See deploy.mdx for steps.", "deploy.md").is_none());
        assert!(find_file_name("Read deploy.md.", "deploy.md").is_some());
    }

    #[test]
    fn excerpts_stay_on_char_boundaries() {
        let text = format!("{}needle{}", "é".repeat(300), "ü".repeat(300));
        let at = text.find("needle").unwrap();
        let cut = excerpt(&text, at);
        assert!(cut.contains("needle"));
        assert!(cut.starts_with('…') && cut.ends_with('…'));
    }

    #[test]
    fn phrases_escape_quotes() {
        assert_eq!(fts_phrase("say \"hi\""), "\"say \"\"hi\"\"\"");
    }
}
