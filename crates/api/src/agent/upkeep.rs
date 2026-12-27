//! Memory upkeep (V0.9.56): a weekly pass over a workspace's memory, on when an administrator turned it on. It looks for three things
//! and edits nothing: pairs of current memory cards on the same topic that give different figures, questions several people asked
//! that were answered with "I found nothing", and verified playbooks no run has read for ninety days. Each finding goes to the review
//! queue with the evidence it rests on. Cards whose evidence changed are already in the queue and are not repeated. No model is
//! asked, so the pass spends no AI allowance; it is bounded by the number of findings instead.

use std::collections::BTreeSet;

use repomemo_domain::MemoryCardSummary;
use repomemo_storage::{AskedQuestion, NewUpkeepFinding, StorageEngine, UPKEEP_PER_PASS_MAX};

use super::evidence::says_insufficient;
use super::shorten;
use super::team_memory::significant_words;
use crate::RepoMemoCore;

/// How far back the pass reads questions, and how long a playbook may go unread.
const QUESTIONS_DAYS: i64 = 30;
const PLAYBOOK_UNUSED_DAYS: i64 = 90;
/// A question has to be asked this many times by at least two people before it is a finding.
const ASKED_TIMES: usize = 3;
const ASKED_PEOPLE: usize = 2;
/// The most pairs of cards compared in one pass.
const PAIRS_MAX: usize = 10;

/// The figures in a text: its numbers, as written.
fn figures(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut current = String::new();
    for character in text.chars().chain(std::iter::once(' ')) {
        if character.is_ascii_digit() || (character == '.' && !current.is_empty()) {
            current.push(character);
        } else if !current.is_empty() {
            let number = current.trim_end_matches('.').to_owned();
            if !number.is_empty() {
                found.insert(number);
            }
            current.clear();
        }
    }
    found
}

/// Pairs of current cards that share at least two significant words of their titles and each give figures that the other does not.
pub(in crate::agent) fn possible_contradictions(
    cards: &[MemoryCardSummary],
) -> Vec<(&MemoryCardSummary, &MemoryCardSummary)> {
    let current = cards.iter().filter(|card| !card.needs_review).collect::<Vec<_>>();
    let mut pairs = Vec::new();
    for (index, first) in current.iter().enumerate() {
        let first_words = significant_words(&first.title);
        let first_figures = figures(&format!("{} {}", first.title, first.body_excerpt));
        for second in &current[index + 1..] {
            let shared = significant_words(&second.title)
                .iter()
                .filter(|word| first_words.contains(word))
                .count();
            if shared < 2 {
                continue;
            }
            let second_figures = figures(&format!("{} {}", second.title, second.body_excerpt));
            if first_figures.is_empty() || second_figures.is_empty() || first_figures == second_figures {
                continue;
            }
            if first_figures.is_subset(&second_figures) || second_figures.is_subset(&first_figures) {
                continue;
            }
            pairs.push((*first, *second));
            if pairs.len() >= PAIRS_MAX {
                return pairs;
            }
        }
    }
    pairs
}

/// A sentence says enough to be compared with this many significant words besides its figures, and is a form's when more files have it.
const WORDS_OF_A_STATEMENT: usize = 4;
const FILES_OF_A_STATEMENT: usize = 3;

/// Sentences of two files with the same words and other figures (V0.14.114), such as two dates or two amounts for one thing: the
/// files and what each says.
pub(in crate::agent) fn differing_statements(files: &[(String, String)]) -> Vec<[(&str, &str); 2]> {
    let mut said: std::collections::BTreeMap<Vec<String>, Vec<(&str, &str)>> = Default::default();
    for (file, text) in files {
        for sentence in text.split('\n').flat_map(|line| line.split(". ")).map(str::trim) {
            if figures(sentence).is_empty() || sentence.chars().count() > 300 {
                continue;
            }
            let mut words = significant_words(sentence);
            words.retain(|word| !word.contains(|letter: char| letter.is_ascii_digit()));
            words.sort();
            if words.len() >= WORDS_OF_A_STATEMENT {
                said.entry(words).or_default().push((file, sentence));
            }
        }
    }
    let mut pairs = Vec::new();
    for statements in said.values() {
        let files: BTreeSet<&str> = statements.iter().map(|(file, _)| *file).collect();
        if files.len() < 2 || files.len() > FILES_OF_A_STATEMENT {
            continue;
        }
        let first = statements[0];
        let other = statements.iter().find(|(file, sentence)| {
            let (here, there) = (figures(first.1), figures(sentence));
            *file != first.0 && !here.is_subset(&there) && !there.is_subset(&here)
        });
        pairs.extend(other.map(|other| [first, *other]));
    }
    pairs.truncate(PAIRS_MAX);
    pairs
}

/// Whether an answer says nothing was found, in the words the router and the loop use for it.
fn found_nothing(answer: &str) -> bool {
    let lower = answer.to_lowercase();
    says_insufficient(answer)
        || [
            "could not find",
            "couldn't find",
            "found nothing",
            "no indexed passage",
            "did not find",
        ]
        .iter()
        .any(|phrase| lower.contains(phrase))
}

/// A question as people word it differently: lower case, one line, without a closing question mark.
fn normal_question(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches(['?', '!', '.', ' '])
        .to_lowercase()
}

/// The words of a question that say what it is about, alphabetically: all a finding may show of it (V0.11.40), never the sentence
/// somebody typed.
pub(in crate::agent) fn shared_words(question: &str) -> String {
    let words: BTreeSet<String> = significant_words(question).into_iter().collect();
    words.into_iter().collect::<Vec<_>>().join(", ")
}

/// The questions asked at least three times by at least two people whose answer was that nothing was found, with how many times.
pub(in crate::agent) fn unanswered_repeats(questions: &[AskedQuestion]) -> Vec<(String, usize)> {
    let mut groups: Vec<(String, usize, BTreeSet<&str>)> = Vec::new();
    for question in questions.iter().filter(|question| found_nothing(&question.answer)) {
        let key = normal_question(&question.label);
        if key.is_empty() {
            continue;
        }
        match groups.iter_mut().find(|group| group.0 == key) {
            Some(group) => {
                group.1 += 1;
                group.2.insert(question.user_id.as_str());
            }
            None => groups.push((key, 1, BTreeSet::from([question.user_id.as_str()]))),
        }
    }
    groups
        .into_iter()
        .filter(|group| group.1 >= ASKED_TIMES && group.2.len() >= ASKED_PEOPLE)
        .map(|group| (group.0, group.1))
        .collect()
}

impl RepoMemoCore {
    /// Runs the pass for one workspace and returns how many findings it added.
    pub async fn run_upkeep(&self, workspace_id: &str) -> anyhow::Result<usize> {
        let mut added = 0;
        let cards = self.storage.list_memory_cards(workspace_id).await?;
        for (first, second) in possible_contradictions(&cards) {
            if added >= UPKEEP_PER_PASS_MAX {
                break;
            }
            let mut ids = [first.id.as_str(), second.id.as_str()];
            ids.sort_unstable();
            let finding = NewUpkeepFinding {
                kind: "possible_contradiction",
                fingerprint: format!("contradiction:{}:{}", ids[0], ids[1]),
                title: format!("Two cards may disagree: {} and {}", shorten(&first.title, 50), shorten(&second.title, 50)),
                detail: "These current memory cards are about the same topic and give different figures. One may be out of date; this is a hint, not a finding that either is wrong.".to_owned(),
                evidence: format!(
                    "{}: {}\n{}: {}",
                    first.title,
                    shorten(&first.body_excerpt, 200),
                    second.title,
                    shorten(&second.body_excerpt, 200)
                ),
                artifact_id: None,
            };
            if self.storage.add_upkeep_finding(workspace_id, &finding).await? {
                added += 1;
            }
        }
        added += self
            .compare_statements(workspace_id, UPKEEP_PER_PASS_MAX - added)
            .await?;
        let since = (chrono::Utc::now() - chrono::Duration::days(QUESTIONS_DAYS)).to_rfc3339();
        let asked = self.storage.asked_questions_since(workspace_id, &since, 2_000).await?;
        for (question, times) in unanswered_repeats(&asked) {
            if added >= UPKEEP_PER_PASS_MAX {
                break;
            }
            // Nobody's words are kept: the fingerprint is a hash and the finding names only the shared words (V0.11.40).
            let words = shared_words(&question);
            let finding = NewUpkeepFinding {
                kind: "unanswered_question",
                fingerprint: format!("unanswered:{}", StorageEngine::content_hash(question.as_bytes())),
                title: format!("A question was asked {times} times and never answered"),
                detail: format!(
                    "At least two people asked it in the last {QUESTIONS_DAYS} days and CAIRN found nothing each time. The workspace may be missing a file or a memory card about: {words}."
                ),
                evidence: format!("Words in common: {words}"),
                artifact_id: None,
            };
            if self.storage.add_upkeep_finding(workspace_id, &finding).await? {
                added += 1;
            }
        }
        let unused_since = (chrono::Utc::now() - chrono::Duration::days(PLAYBOOK_UNUSED_DAYS)).to_rfc3339();
        for playbook in self.workspace_playbooks(workspace_id).await {
            if added >= UPKEEP_PER_PASS_MAX {
                break;
            }
            if playbook.updated_at.as_str() >= unused_since.as_str()
                || self
                    .storage
                    .playbook_read_since(workspace_id, &playbook.name, &unused_since)
                    .await?
            {
                continue;
            }
            let finding = NewUpkeepFinding {
                kind: "unused_playbook",
                fingerprint: format!("unused-playbook:{}", playbook.name.to_lowercase()),
                title: format!("Playbook not used in {PLAYBOOK_UNUSED_DAYS} days: {}", playbook.name),
                detail: "No run has read this verified playbook for ninety days. It may no longer fit how the team works, or CAIRN may not know when to use it.".to_owned(),
                evidence: format!("{}: {} (use it when: {})", playbook.name, playbook.description, playbook.when),
                artifact_id: Some(playbook.artifact_id.clone()),
            };
            if self.storage.add_upkeep_finding(workspace_id, &finding).await? {
                added += 1;
            }
        }
        self.storage.mark_upkeep_run(workspace_id).await?;
        Ok(added)
    }
}

impl RepoMemoCore {
    /// Puts statements of current documents that differ in a figure in the review queue. Older versions of one document are left
    /// out: they are meant to differ.
    async fn compare_statements(&self, workspace_id: &str, most: usize) -> anyhow::Result<usize> {
        let states = self.storage.workspace_lifecycle_states(workspace_id).await?;
        let current = |id: &str| {
            let state = states.get(id).map(|(status, _)| status.as_str());
            !matches!(state, Some("outdated" | "superseded"))
        };
        let documents = self
            .storage
            .list_artifacts(workspace_id)
            .await?
            .into_iter()
            .filter(|file| {
                use repomemo_domain::ArtifactType::*;
                !matches!(file.artifact_type, CodeFile | Image | Repository | Issue | Pr) && current(&file.id)
            });
        let titles: std::collections::HashMap<String, String> = documents.map(|file| (file.id, file.title)).collect();
        let mut texts: Vec<(String, String)> = self.storage.chunk_openings(workspace_id).await?.into_iter().collect();
        texts.retain(|(file, _)| titles.contains_key(file));
        texts.sort();
        let mut added = 0;
        for [first, second] in differing_statements(&texts) {
            let named = [&titles[first.0], &titles[second.0]];
            if added >= most
                || crate::text_relations::title_stem(named[0]) == crate::text_relations::title_stem(named[1])
            {
                continue;
            }
            let both = format!("{}\n{}", first.1, second.1);
            let finding = NewUpkeepFinding {
                kind: "possible_contradiction",
                fingerprint: format!("statements:{}", StorageEngine::content_hash(both.as_bytes())),
                title: format!("Two files may disagree: {} and {}", shorten(named[0], 50), shorten(named[1], 50)),
                detail: "They say the same with different figures. One may be out of date; this is a hint, not a finding that either is wrong."
                    .to_owned(),
                evidence: format!("{}: {}\n{}: {}", named[0], first.1, named[1], second.1),
                artifact_id: Some(first.0.to_owned()),
            };
            if self.storage.add_upkeep_finding(workspace_id, &finding).await? {
                added += 1;
            }
        }
        Ok(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str, title: &str, body: &str, needs_review: bool) -> MemoryCardSummary {
        MemoryCardSummary {
            id: id.to_owned(),
            workspace_id: "w1".to_owned(),
            title: title.to_owned(),
            body_excerpt: body.to_owned(),
            source: "chat".to_owned(),
            evidence_count: 1,
            created_at: String::new(),
            updated_at: String::new(),
            needs_review,
        }
    }

    #[test]
    fn two_files_that_give_other_figures_for_one_thing_are_paired() {
        let text = |file: &str, text: &str| (file.to_owned(), text.to_owned());
        let files = [
            text(
                "a",
                "The retention period for customer invoices is 5 years. Page 1 of 3",
            ),
            text("b", "Notes.\nThe retention period for customer invoices is 10 years."),
            text("c", "The harbour master signs the crane inspection on 4 May."),
            text("d", "The harbour master signs the crane inspection on 4 May."),
        ];
        let pairs = differing_statements(&files);
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0][0].0, pairs[0][1].0), ("a", "b"));
        assert!(pairs[0][1].1.contains("10 years"));
    }

    #[test]
    fn two_current_cards_on_a_topic_with_different_figures_may_disagree() {
        let cards = [
            card("a", "Upload size limit", "The upload limit is 20 MB.", false),
            card("b", "Upload size limit policy", "Uploads are capped at 50 MB.", false),
            card("c", "Upload size limit old", "The limit was 10 MB.", true),
            card("d", "Retry policy", "Five attempts.", false),
            card(
                "e",
                "Upload size limit note",
                "The upload limit is 20 MB and uploads work.",
                false,
            ),
        ];
        let pairs = possible_contradictions(&cards);
        let ids = pairs
            .iter()
            .map(|(a, b)| (a.id.as_str(), b.id.as_str()))
            .collect::<Vec<_>>();
        assert!(ids.contains(&("a", "b")));
        assert!(
            !ids.iter().any(|(a, b)| *a == "c" || *b == "c"),
            "a card needing review is already in the queue"
        );
        assert!(!ids.iter().any(|(a, b)| *a == "d" || *b == "d"));
        assert!(!ids.contains(&("a", "e")), "the same figure is no disagreement");
    }

    #[test]
    fn a_question_is_a_finding_when_several_people_got_no_answer_three_times() {
        let asked = |label: &str, user: &str, answer: &str| AskedQuestion {
            label: label.to_owned(),
            answer: answer.to_owned(),
            user_id: user.to_owned(),
        };
        let nothing = "I could not find anything about that in the files.";
        let questions = [
            asked("Where is the SLA?", "u1", nothing),
            asked("where is the sla", "u2", nothing),
            asked("Where is the SLA", "u1", nothing),
            asked("Who owns billing?", "u1", nothing),
            asked("Who owns billing?", "u1", nothing),
            asked("Who owns billing?", "u1", nothing),
            asked("What is retry?", "u1", "Retries wait twice as long."),
            asked("What is retry?", "u2", "Retries wait twice as long."),
            asked("What is retry?", "u3", "Retries wait twice as long."),
        ];
        assert_eq!(unanswered_repeats(&questions), vec![("where is the sla".to_owned(), 3)]);
        // Only the words that say what it is about are ever shown.
        let words = shared_words("where is the sla for billing");
        assert!(words.contains("sla") && words.contains("billing"));
        assert!(!words.contains("where"));
    }

    #[test]
    fn figures_are_the_numbers_as_written() {
        assert_eq!(
            figures("Limit 20 MB, 1.5 retries and v2.")
                .into_iter()
                .collect::<Vec<_>>(),
            vec!["1.5".to_owned(), "2".to_owned(), "20".to_owned()]
        );
    }
}
