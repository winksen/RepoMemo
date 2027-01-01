//! Writing the summary of a connected repository as a CAIRN job (V0.11.79). The model writes it from the repository overview and
//! the opening of its key files; it is saved on the repository's page only when the person confirms the proposal.

use anyhow::Result;
use repomemo_domain::{AgentProposal, AgentProposalKind, AgentProposalState, AgentReply, AgentRequest, RepoSummary};
use serde_json::json;

use super::reply;
use crate::RepoMemoCore;

impl RepoMemoCore {
    pub(in crate::agent) async fn agent_summarize_repository(
        &self,
        request: &AgentRequest,
        subject: &str,
    ) -> Result<AgentReply> {
        let mut repositories = self.list_repo_sources(&request.workspace_id).await?;
        // A linked folder has no history or overview to summarize.
        repositories.retain(|repository| !repository.folder);
        if repositories.is_empty() {
            return Ok(reply(
                "No repository is connected to this workspace, so there is none to summarize.",
            ));
        }
        let names = repositories
            .iter()
            .map(|repository| repository.name.as_str())
            .collect::<Vec<_>>();
        let Some(index) = named_repository(subject, &names) else {
            return Ok(reply(format!(
                "Which repository should I summarize? This workspace has: {}.",
                names.join(", ")
            )));
        };
        let repository = &repositories[index];
        let summary = self
            .write_repo_summary(&repository.id, request.provider_id.as_deref().unwrap_or_default())
            .await?;
        let mut result = reply(summary.summary_markdown.clone());
        result.generated = true;
        result.citations = summary.citations.clone();
        result.warnings = summary.warnings.clone();
        result.proposals = vec![save_proposal(&repository.id, &repository.name, &summary)];
        Ok(result)
    }
}

/// The repository the words name: the longest name found in them, or the only repository when they name none.
fn named_repository(words: &str, names: &[&str]) -> Option<usize> {
    let words = words.to_lowercase();
    names
        .iter()
        .enumerate()
        .filter(|(_, name)| words.contains(&name.to_lowercase()))
        .max_by_key(|(_, name)| name.len())
        .map(|(index, _)| index)
        .or_else(|| (names.len() == 1).then_some(0))
}

/// The offer to keep the summary on the repository's page. It shows the whole text, so what is saved is what was read.
fn save_proposal(source_id: &str, name: &str, summary: &RepoSummary) -> AgentProposal {
    AgentProposal {
        id: "1".to_owned(),
        kind: AgentProposalKind::SaveRepositorySummary,
        state: AgentProposalState::Pending,
        title: format!("Save the summary on the page of {name}"),
        detail: format!(
            "Replace the summary on the repository page of **{name}** with this one. Everyone who can read this workspace sees it there.\n\n{}",
            summary.summary_markdown
        ),
        payload: json!({ "source_id": source_id, "summary": summary }),
        outcome: None,
        untrusted_sources: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::named_repository;

    #[test]
    fn the_longest_name_wins_and_a_single_repository_needs_none() {
        let names = ["api", "api-gateway"];
        assert_eq!(
            named_repository("Summarize the repository API-Gateway", &names),
            Some(1)
        );
        assert_eq!(named_repository("summarize api", &names), Some(0));
        assert_eq!(named_repository("summarize it", &names), None);
        assert_eq!(named_repository("", &["ledger"]), Some(0));
    }
}
