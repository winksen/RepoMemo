//! What else is on the subject of a file (V0.14.116): the nearest files by meaning, or by the words of its title without a model for
//! that, and the memory cards on the same words.

use anyhow::Result;
use repomemo_domain::{ArtifactSummary, KnowledgeEdgeKind, RelatedItem, SearchRequest};

use crate::text_relations::{text_relations, title_stem, TextFile};
use crate::RepoMemoCore;

const FILES: usize = 6;
const CARDS: usize = 3;
/// Files that mean less alike than this are not on one subject.
const ALIKE: f32 = 0.5;
/// The passages read of each file to say what two share.
const OPENING: usize = 20;

impl RepoMemoCore {
    pub async fn related_items(&self, file: &ArtifactSummary) -> Result<Vec<RelatedItem>> {
        let workspace_id = &file.workspace_id;
        let subject = title_stem(&file.title);
        let states = self.storage.workspace_lifecycle_states(workspace_id).await?;
        let mut files = self.storage.list_artifacts(workspace_id).await?;
        files.retain(|other| {
            let state = states.get(&other.id).map(|(status, _)| status.as_str());
            !matches!(state, Some("outdated" | "superseded"))
        });
        let mut near: Vec<(&ArtifactSummary, String)> = Vec::new();
        if let Some(settings) = self.embedding_provider_for_workspace(workspace_id).await? {
            let model = settings.embedding_model_name();
            let meanings = self.file_meanings(workspace_id, Some(model), &files).await?;
            if let Some(here) = meanings.centroids.get(&file.id) {
                let alike = |other: &ArtifactSummary| -> Option<f32> {
                    let there = meanings
                        .centroids
                        .get(&other.id)
                        .filter(|there| there.len() == here.len())?;
                    Some(here.iter().zip(there.iter()).map(|(a, b)| a * b).sum())
                };
                let mut scored: Vec<_> = files
                    .iter()
                    .filter(|other| other.id != file.id)
                    .filter_map(|other| Some((other, alike(other)?)))
                    .filter(|(_, score)| *score >= ALIKE)
                    .collect();
                scored.sort_by(|left, right| right.1.total_cmp(&left.1));
                let reason = |score: f32| format!("{:.0}% alike in what it says", score * 100.0);
                near = scored
                    .into_iter()
                    .take(FILES)
                    .map(|(other, score)| (other, reason(score)))
                    .collect();
            }
        }
        if near.is_empty() && !subject.is_empty() {
            let request = SearchRequest {
                workspace_id: workspace_id.clone(),
                query: subject.clone(),
                ..Default::default()
            };
            for hit in self.search_workspace(request).await? {
                let known = |id: &str| id == file.id || near.iter().any(|(other, _)| other.id == id);
                if near.len() < FILES && !known(&hit.artifact_id) {
                    let other = files.iter().find(|other| other.id == hit.artifact_id);
                    near.extend(other.map(|other| (other, "Holds the words of this title".to_owned())));
                }
            }
        }
        self.say_what_is_shared(file, &mut near).await?;
        let related = |kind: &str, id: &str, title: &str, reason: String| RelatedItem {
            kind: kind.to_owned(),
            id: id.to_owned(),
            title: title.to_owned(),
            reason,
        };
        let mut found: Vec<RelatedItem> = near
            .into_iter()
            .map(|(other, reason)| related("file", &other.id, &other.title, reason))
            .collect();
        if !subject.is_empty() {
            let cards = self.storage.search_memory_cards(workspace_id, &subject).await?;
            let cards = cards.iter().filter(|card| !card.needs_review).take(CARDS);
            found.extend(cards.map(|card| {
                related(
                    "card",
                    &card.id,
                    &card.title,
                    "Holds the words of this title".to_owned(),
                )
            }));
        }
        Ok(found)
    }

    /// A number both quote, or one name but for a version, says more than how alike they are.
    async fn say_what_is_shared(&self, file: &ArtifactSummary, near: &mut [(&ArtifactSummary, String)]) -> Result<()> {
        let mut texts = Vec::new();
        for id in std::iter::once(&file.id).chain(near.iter().map(|(other, _)| &other.id)) {
            let chunks = self.storage.list_chunks_for_artifact(id).await?;
            let opening: Vec<String> = chunks.into_iter().take(OPENING).map(|chunk| chunk.text).collect();
            texts.push(opening.join("\n"));
        }
        let named = std::iter::once(file)
            .chain(near.iter().map(|(other, _)| *other))
            .zip(&texts);
        let files: Vec<TextFile> = named
            .map(|(file, text)| TextFile {
                id: &file.id,
                title: &file.title,
                folder: None,
                text,
            })
            .collect();
        let edges = text_relations(&files);
        for (other, reason) in near.iter_mut() {
            let joins = |edge: &&repomemo_domain::KnowledgeEdge| {
                matches!(edge.kind, KnowledgeEdgeKind::Reference | KnowledgeEdgeKind::Version)
                    && [&edge.source, &edge.target].contains(&&file.id)
                    && [&edge.source, &edge.target].contains(&&other.id)
            };
            if let Some(shared) = edges.iter().find(joins).and_then(|edge| edge.reason.clone()) {
                *reason = shared;
            }
        }
        Ok(())
    }
}
