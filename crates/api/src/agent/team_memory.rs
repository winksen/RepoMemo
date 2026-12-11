//! Team memory first (V0.9.50). At the start of a run of the loop CAIRN is given the memory cards that match the message, the ones
//! whose evidence still holds first, as handles `M1`, `M2`, … in a *Team memory* block. The team wrote those cards down on purpose,
//! so CAIRN is told to prefer a current card to a passage that disagrees with it, to say when they disagree, and to treat a card marked
//! as needing review as possibly out of date. A card it cites is shown in the chat with its review state.

use repomemo_domain::MemoryCardSummary;

use super::tools::atoms::EvidenceLedger;
use super::{words_of, FILLER_WORDS, QUESTION_WORDS};
use crate::RepoMemoCore;

/// The most cards a run starts with.
pub const TEAM_MEMORY_CARDS: usize = 8;
/// The most cards weighed by their words before the best are kept.
const CARD_CANDIDATES: i64 = 30;
/// The most cards of the organization's knowledge workspace added to a run's (V0.9.110).
pub const KNOWLEDGE_CARDS: usize = 3;
/// The most characters of a card's text given to the model.
const CARD_CHARS: usize = 220;

/// The words of a message that can find a card: not filler, not a question word, at least three letters, each once.
pub(in crate::agent) fn significant_words(message: &str) -> Vec<String> {
    let mut words = Vec::new();
    for word in words_of(message) {
        if word.chars().count() >= 3
            && !FILLER_WORDS.contains(&word.as_str())
            && !QUESTION_WORDS.contains(&word.as_str())
            && !words.contains(&word)
        {
            words.push(word);
        }
        if words.len() == 8 {
            break;
        }
    }
    words
}

/// Merges the cards found by words with those found by meaning, by rank: a card found both ways comes before one found
/// only one way at the same place.
fn fuse_ids(by_words: &[String], by_meaning: &[String]) -> Vec<String> {
    let mut scored: Vec<(&String, f64)> = Vec::new();
    for list in [by_words, by_meaning] {
        for (rank, id) in list.iter().enumerate() {
            let score = 1.0 / (60.0 + rank as f64);
            match scored.iter_mut().find(|(known, _)| *known == id) {
                Some((_, total)) => *total += score,
                None => scored.push((id, score)),
            }
        }
    }
    scored.sort_by(|left, right| right.1.total_cmp(&left.1));
    scored.into_iter().map(|(id, _)| id.clone()).collect()
}

/// The *Team memory* block of the system message, one line a card.
pub(in crate::agent) fn team_memory_block(cards: &[(String, MemoryCardSummary)], own_workspace_id: &str) -> String {
    let lines = cards
        .iter()
        .map(|(handle, card)| {
            let state = match (card.needs_review, card.workspace_id == own_workspace_id) {
                (true, _) => "needs review",
                (false, true) => "current",
                (false, false) => "current, from the organization's knowledge workspace",
            };
            let text = card.body_excerpt.split_whitespace().collect::<Vec<_>>().join(" ");
            let text: String = text.chars().take(CARD_CHARS).collect();
            format!("[{handle}] {} ({state}): {text}", card.title)
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Team memory: cards the team saved on purpose. Prefer a card that is current to a passage that disagrees with it, and say when they disagree. A card marked needs review may be out of date. Cite a card by its handle, such as [M1].\n{lines}"
    )
}

impl RepoMemoCore {
    /// The cards of a workspace that answer a message, those whose evidence still holds first and the better match
    /// before the others.
    pub(in crate::agent) async fn cards_for(
        &self,
        workspace_id: &str,
        words: &[String],
        message: &str,
    ) -> Option<Vec<MemoryCardSummary>> {
        let by_words = self
            .storage
            .memory_card_ids_by_words(workspace_id, words, CARD_CANDIDATES)
            .await
            .ok()?;
        // Meaning is a help: without a provider, or when it fails, the words decide.
        let by_meaning = match self.query_embedding(workspace_id, None, message).await {
            Ok(Some((model, vector))) => self
                .storage
                .memory_card_ids_by_meaning(workspace_id, &model, &vector, TEAM_MEMORY_CARDS)
                .await
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let ids = fuse_ids(&by_words, &by_meaning);
        let mut cards = self.storage.memory_cards_by_ids(workspace_id, &ids).await.ok()?;
        cards.sort_by_key(|card| card.needs_review);
        Some(cards)
    }

    /// The memory cards that match a message, given handles in the run's ledger, as the block for the prompt; none when no card
    /// matches or the cards cannot be read.
    pub(in crate::agent) async fn team_memory(
        &self,
        ledger: &mut EvidenceLedger,
        workspace_id: &str,
        message: &str,
    ) -> Option<String> {
        let words = significant_words(message);
        if words.is_empty() {
            return None;
        }
        let mut found = self.cards_for(workspace_id, &words, message).await?;
        found.truncate(TEAM_MEMORY_CARDS);
        // The organization's knowledge workspace adds its current cards, after the workspace's own (V0.9.110).
        if let Some(knowledge) = ledger.knowledge_workspace().map(str::to_owned) {
            if let Some(shared) = self.cards_for(&knowledge, &words, message).await {
                let added: Vec<MemoryCardSummary> = shared
                    .into_iter()
                    .filter(|card| !card.needs_review)
                    .take(KNOWLEDGE_CARDS)
                    .filter(|card| !found.iter().any(|known| known.id == card.id))
                    .collect();
                found.extend(added);
            }
        }
        if found.is_empty() {
            return None;
        }
        let with_handles = found
            .into_iter()
            .map(|card| (ledger.card_handle_for(&card), card))
            .collect::<Vec<_>>();
        Some(team_memory_block(&with_handles, workspace_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str, title: &str, body: &str, needs_review: bool, evidence: i64) -> MemoryCardSummary {
        MemoryCardSummary {
            id: id.to_owned(),
            workspace_id: "w1".to_owned(),
            title: title.to_owned(),
            body_excerpt: body.to_owned(),
            source: "chat".to_owned(),
            evidence_count: evidence,
            created_at: "2026-01-01".to_owned(),
            updated_at: "2026-01-01".to_owned(),
            needs_review,
        }
    }

    #[test]
    fn the_words_that_can_find_a_card_leave_out_filler() {
        let words = significant_words("What did we decide about the retries policy?");
        assert!(words.contains(&"retries".to_owned()) && words.contains(&"policy".to_owned()));
        assert!(!words.contains(&"what".to_owned()) && !words.contains(&"the".to_owned()));
        assert!(significant_words("? ! a an").is_empty());
    }

    #[test]
    fn a_card_found_by_words_and_by_meaning_comes_first() {
        let ids = |list: &[&str]| list.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            fuse_ids(&ids(&["words", "both"]), &ids(&["meaning", "both"])),
            ids(&["both", "words", "meaning"])
        );
        assert!(fuse_ids(&[], &[]).is_empty());
    }

    #[test]
    fn the_block_marks_a_card_that_needs_review_and_tells_cairn_to_prefer_a_current_one() {
        let block = team_memory_block(
            &[
                (
                    "M1".to_owned(),
                    card("a", "Retry decision", "Capped at five.", false, 1),
                ),
                ("M2".to_owned(), card("b", "Old rule", "Three retries.", true, 1)),
                ("M3".to_owned(), card("c", "Shared rule", "Reviewed yearly.", false, 1)),
            ],
            "w2",
        );
        assert!(block
            .contains("[M1] Retry decision (current, from the organization's knowledge workspace): Capped at five."));
        assert!(block.contains("[M2] Old rule (needs review): Three retries."));
        assert!(block.contains("Prefer a card that is current"));
        assert!(block.contains("say when they disagree"));
    }
}
