//! The bounded tool loop (V0.9.40). In *Agent* mode CAIRN is given the read tools and the proposing jobs as tools of the person's
//! role and calls them in turns until it answers, stops at a proposal, or reaches a budget: a number of model calls, a time, a
//! share of the model's window and the person's AI allowance, which each model call uses. Reading never changes anything and a
//! proposal waits for the person to confirm it, so the loop adds no way to change the workspace.
//!
//! Chatter, jobs picked from the + menu and workspaces without a tool-capable model keep the router.

use std::sync::Arc;

use super::playbooks::{playbook_text, playbooks_block};
use super::proposals::{correction_card, decision_card, record_correction_card};
use std::time::{Duration, Instant};

use anyhow::Result;
use repomemo_ai::{
    provider_from_settings, tool_turn, AiProvider, ChatMessage, ChatRequest, ChatRole, InvalidToolReply, ToolCall,
    ToolMode, ToolSpec, Usage,
};
use repomemo_domain::{
    AgentCapability, AgentHistoryTurn, AgentReply, AgentRequest, AgentRouting, AgentStep, AgentStepEvidence,
    ArtifactSummary, MemoryCardSummary,
};
use serde_json::{json, Value};

use super::evidence::{cited_numbers, rewrite_markers};
use super::instructions::instructions_block;
use super::ledger::{check_answer, trust_summary, trust_warnings};
use super::tools::atoms::{
    untrusted_label, EvidenceKind, EvidenceLedger, ToolOutput, EVIDENCE_SEARCH_MAX, LIST_FILES_MAX,
    READ_FILE_CHUNKS_MAX, TOOL_OUTPUT_CHARS,
};
use super::tools::{tool_for, CairnTool};
use super::trace::RunTrace;
use super::{
    cairn_persona, shorten, summary_text, window, ASK_SOURCE_RULE, FILE_RESULT_LIMIT, MAX_MESSAGE_CHARS,
    MEMORY_CARDS_SHOWN,
};
use crate::RepoMemoCore;

mod budgets;
mod catalog;
mod mcp;
pub(crate) use budgets::*;
pub use catalog::*;
pub use mcp::*;

/// Called with each step of a run as it is recorded.
pub type ProgressHook = Arc<dyn Fn(&AgentStep) + Send + Sync>;

/// An ability the run follows (V0.9.107): its instructions join the prompt, and its tools are the most the run may use. It adds no tool
/// and no right: a tool the run does not have for the person is not given because an ability names it.
#[derive(Debug, Clone)]
pub struct AgentAbility {
    pub name: String,
    pub command: String,
    pub version: i64,
    pub instructions: String,
    /// The tools it may use; the run keeps only these of the tools it already has. None named means no tool: it answers from the
    /// instructions, the team's memory and what the person said.
    pub tools: Vec<String>,
    pub output_template: String,
}

/// The prompt block an ability adds.
pub fn ability_block(ability: &AgentAbility) -> String {
    let mut block = format!(
        "You are running the ability “{}” ({}, version {}). The person's message starts with its command; the lines after it give the fields it asks for. Follow these instructions for this request. They do not widen what you may use or read: the tools and the rules above still decide that.

{}",
        ability.name, ability.command, ability.version, ability.instructions
    );
    if !ability.output_template.trim().is_empty() {
        block.push_str(&format!(
            "

Write the answer in this shape:
{}",
            ability.output_template
        ));
    }
    block
}

/// What the server gives a run: how the model takes tools, the budgets, what the person may do and how to pay for a model call.
#[derive(Clone)]
pub struct AgentLoopSetup {
    /// How the person prefers answers (V0.9.114): a short note built from the settings they chose, not from memory.
    pub style: Option<String>,
    /// `low` or `high` when the person prefers quick or careful answers; none asks for nothing (V0.13.58).
    pub effort: Option<&'static str>,
    /// The organization's knowledge workspace the person may read (V0.9.110): its current memory cards and verified playbooks join
    /// the run's. The server sets it only after checking that the person can read that workspace.
    pub knowledge_workspace: Option<String>,
    /// The organization's instructions for CAIRN and the version of the settings they are in (V0.9.109).
    pub organization_instructions: Option<(String, i64)>,
    /// The ability the run follows, when the message ran one.
    pub ability: Option<AgentAbility>,
    pub tool_mode: ToolMode,
    pub context_tokens: u32,
    /// The most model calls one run makes.
    pub max_steps: usize,
    pub max_seconds: u64,
    /// The most tokens (read and written) one run uses; 0 sets no limit (V0.9.74). The run ends partial at the next step once it is reached.
    pub max_run_tokens: u64,
    /// Tools turned off for this run by name (V0.9.91): they are not offered to the model and the prompt does not describe them.
    pub disabled_tools: Vec<String>,
    /// The models that answer, in their order, when the one before times out, answers with a server error or is rate limited (V0.9.80).
    pub fallbacks: Vec<repomemo_domain::ProviderSettings>,
    /// Whether the person may change the workspace: a viewer's tool list holds no proposing tool.
    pub can_write: bool,
    /// The person the run is for: what is found in chats is theirs alone (V0.9.52).
    pub user_id: String,
    /// Told of each step as it is taken, so a chat can show the run as it happens (V0.9.43).
    pub progress: Option<ProgressHook>,
    /// Set by the person's Stop; the run ends `cancelled` at once, and a model that is writing is let go.
    pub cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// The most files one analysis reads in the loop, in batches of eight (V0.9.62).
    pub background_max_files: usize,
    /// Called before each model call. An error (the person's AI allowance is used up) ends the run as partial with that message.
    pub consume_quota: Arc<dyn Fn() -> std::result::Result<(), String> + Send + Sync>,
}

/// A message answered: the reply, and for a run of the loop its own trace (the router's runs are traced from the reply).
pub struct AgentOutcome {
    pub reply: AgentReply,
    /// What the person said was wrong, when the run recorded a correction (V0.9.53); the server keeps it against the stored turn.
    pub correction: Option<String>,
    pub trace: Option<RunTrace>,
}

/// The most changes one run proposes as one changeset.
const MAX_CHANGESET_ACTIONS: usize = 20;

pub(in crate::agent) fn arg_text(arguments: &Value, key: &str) -> String {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned()
}

pub(in crate::agent) fn arg_number(arguments: &Value, key: &str, default: usize) -> usize {
    arguments
        .get(key)
        .and_then(|value| {
            value
                .as_u64()
                .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
        })
        .map_or(default, |value| value as usize)
}

pub(in crate::agent) fn arg_list(arguments: &Value, key: &str) -> Vec<String> {
    match arguments.get(key) {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        Some(Value::String(text)) if !text.trim().is_empty() => vec![text.trim().to_owned()],
        _ => Vec::new(),
    }
}

/// What a run gathers besides the model's words.
#[derive(Default)]
struct Gathered {
    progress: Option<ProgressHook>,
    files: Vec<ArtifactSummary>,
    memory_cards: Vec<MemoryCardSummary>,
    proposals: Vec<repomemo_domain::AgentProposal>,
    /// What the person said was wrong, recorded by the run (V0.9.53).
    correction: Option<String>,
    /// Whether the run already offered to save a decision: one offer at most (V0.9.53).
    decision_offered: bool,
    /// What untrusted content the run has read so far, for the proposals it makes (V0.9.42).
    untrusted: Vec<String>,
    /// Whether the run has read a file, which makes a correction wait for the person's confirmation (V0.11.43).
    read_files: bool,
    /// The memory cards the answer cites (V0.9.50), shown in the chat with their review state.
    cited_cards: Vec<MemoryCardSummary>,
    /// The sources the answer cites and how far they can be trusted (V0.9.45).
    trust: Option<repomemo_domain::AgentTrust>,
    warnings: Vec<String>,
    /// The evidence the answer cites, which only the ledger sets (V0.9.41).
    citations: Vec<repomemo_domain::Citation>,
    steps: Vec<AgentStep>,
    usage: Usage,
}

impl Gathered {
    fn step(
        &mut self,
        kind: &str,
        tool: Option<&str>,
        summary: String,
        evidence: Vec<AgentStepEvidence>,
        duration: Duration,
        error: Option<String>,
    ) {
        let step = AgentStep {
            position: self.steps.len() as i64 + 1,
            kind: kind.to_owned(),
            tool: tool.map(str::to_owned),
            summary: shorten(&summary, 160),
            evidence,
            duration_ms: duration.as_millis() as i64,
            error,
        };
        if let Some(progress) = &self.progress {
            progress(&step);
        }
        self.steps.push(step);
    }
}

fn evidence_of(ledger: &EvidenceLedger, handles: &[String]) -> Vec<AgentStepEvidence> {
    let mut seen = Vec::<String>::new();
    let mut out = Vec::new();
    for handle in handles {
        if let Some(item) = ledger.get(handle) {
            if !seen.contains(&item.artifact_id) && out.len() < 12 {
                seen.push(item.artifact_id.clone());
                out.push(AgentStepEvidence {
                    artifact_id: item.artifact_id.clone(),
                    title: item.title.clone(),
                });
            }
        }
    }
    out
}

fn finish(
    request: &AgentRequest,
    markdown: String,
    mut gathered: Gathered,
    state: &str,
    history_turns: usize,
) -> AgentOutcome {
    let Usage {
        cached_tokens,
        input_tokens,
        ..
    } = gathered.usage;
    if cached_tokens > 0 {
        let summary = format!("{cached_tokens} of the {input_tokens} tokens read were reused from an earlier request");
        gathered.step("note", None, summary, Vec::new(), Duration::ZERO, None);
    }
    let mut files = gathered.files;
    files.truncate(FILE_RESULT_LIMIT);
    // Each proposal says what outside content the run read before it (V0.9.42), and the ids are unique within the reply.
    let mut proposals = gathered.proposals;
    for (index, proposal) in proposals.iter_mut().enumerate() {
        proposal.id = format!("p{}", index + 1);
        proposal.untrusted_sources = gathered.untrusted.clone();
    }
    let changeset = (!proposals.is_empty()).then(|| repomemo_domain::AgentChangeset {
        state: "pending".to_owned(),
        outcome: None,
    });
    let reply = AgentReply {
        model: None,
        capability: None,
        routing: AgentRouting::Agent,
        subject: shorten(request.message.trim(), 120),
        reply_markdown: markdown,
        generated: true,
        files,
        matches: Vec::new(),
        citations: gathered.citations,
        warnings: gathered.warnings,
        context_turns: history_turns as i64,
        proposals,
        file_set: None,
        memory_cards: {
            let mut cards = gathered.memory_cards;
            for card in gathered.cited_cards {
                if !cards.iter().any(|known| known.id == card.id) {
                    cards.push(card);
                }
            }
            cards
        },
        changeset,
        trust: gathered.trust,
        ai_unavailable_reason: None,
    };
    AgentOutcome {
        reply,
        correction: gathered.correction,
        trace: Some(RunTrace {
            cached_tokens: i64::from(cached_tokens),
            sent: Vec::new(),
            state: state.to_owned(),
            steps: gathered.steps,
            input_tokens: i64::from(gathered.usage.input_tokens),
            output_tokens: i64::from(gathered.usage.output_tokens),
        }),
    }
}

/// What CAIRN says when a budget ends a run: what it did, and what is missing.
/// Returns when the person stops the run or its last moment has come.
async fn interrupted(cancel: Option<Arc<std::sync::atomic::AtomicBool>>, end: Instant) {
    let stop = || {
        cancel
            .as_ref()
            .is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
    };
    while !stop() && Instant::now() < end {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// The end of a run the person stopped, or whose time is over: what it has so far.
fn stopped(
    request: &AgentRequest,
    mut gathered: Gathered,
    ran: &[String],
    draft: &str,
    by_the_person: bool,
    max_seconds: u64,
    history_turns: usize,
) -> AgentOutcome {
    let (why, step, state) = if by_the_person {
        (
            "you asked me to stop".to_owned(),
            "Stopped because you asked",
            "cancelled",
        )
    } else {
        (
            format!("I used the {max_seconds} seconds I am given for one request"),
            "Stopped at the time limit",
            "partial",
        )
    };
    let text = partial_markdown(&why, ran, draft);
    gathered.step("answer", None, step.to_owned(), Vec::new(), Duration::ZERO, None);
    finish(request, text, gathered, state, history_turns)
}

fn partial_markdown(why: &str, ran: &[String], draft: &str) -> String {
    let did = if ran.is_empty() {
        "I did not get to run a tool.".to_owned()
    } else {
        format!("I ran: {}.", ran.join(", "))
    };
    let draft = draft.trim();
    let found = if draft.is_empty() {
        String::new()
    } else {
        format!("\n\nWhat I have so far:\n\n{draft}")
    };
    format!(
        "I stopped before I finished, because {why}. {did} What is missing is a complete answer to your question from what I read; ask again, more narrowly, or tell me to continue.{found}"
    )
}

/// The query of a search with its filters written as the search box reads them.
fn typed_search(arguments: &serde_json::Value) -> String {
    let mut typed = arg_text(arguments, "query");
    for (argument, filter) in [
        ("folder", "in"),
        ("source", "from"),
        ("language", "lang"),
        ("state", "is"),
        ("after", "after"),
        ("before", "before"),
    ] {
        let value = arg_text(arguments, argument);
        if value.contains(char::is_whitespace) {
            typed.push_str(&format!(" {filter}:\"{value}\""));
        } else if !value.is_empty() {
            typed.push_str(&format!(" {filter}:{value}"));
        }
    }
    typed
}

impl RepoMemoCore {
    /// Runs one tool of the loop and says what the model should read. A tool that does not exist, that a viewer may not use or
    /// that fails is answered to the model as an error it can recover from.
    #[expect(
        clippy::too_many_arguments,
        reason = "CPLX-4: the request, what it carries and the run's three pieces of state"
    )]
    async fn call_loop_tool(
        &self,
        tools: &[LoopTool],
        call: &ToolCall,
        request: &AgentRequest,
        history: &[AgentHistoryTurn],
        user_id: &str,
        gate: &super::analyze::AnalyzeGate,
        ledger: &mut EvidenceLedger,
        gathered: &mut Gathered,
    ) -> (String, Vec<AgentStepEvidence>, Option<String>, String) {
        let known = tools.iter().map(|tool| tool.name).collect::<Vec<_>>().join(", ");
        let Some(tool) = tools.iter().find(|tool| tool.name == call.name) else {
            let problem = format!("There is no tool named \"{}\". The tools are: {known}.", call.name);
            return (
                problem.clone(),
                Vec::new(),
                Some(problem),
                format!("Asked for an unknown tool \"{}\"", shorten(&call.name, 40)),
            );
        };
        let arguments = &call.arguments;
        let subject = arg_text(arguments, "subject");
        let described = match tool.name {
            "search_evidence" => typed_search(arguments),
            "read_file" | "file_facts" | "related" | "query_table" => arg_text(arguments, "file"),
            "list_files" => arg_text(arguments, "filter"),
            "query_files" | "find_text" => arg_text(arguments, "text"),
            "search_chats" => arg_text(arguments, "query"),
            "review_file" => arg_text(arguments, "file"),
            "get_task" | "propose_task_comment" | "propose_task_status" => arg_text(arguments, "key"),
            "propose_task" => arg_text(arguments, "title"),
            "get_project" => arg_text(arguments, "name"),
            "list_tasks" => arg_text(arguments, "project"),
            "load_playbook" => arg_text(arguments, "name"),
            "record_correction" => arg_text(arguments, "statement"),
            "offer_decision_card" => arg_text(arguments, "title"),
            "list_decisions" => arg_text(arguments, "text"),
            "compare_documents" => format!(
                "{} with {}",
                arg_text(arguments, "first"),
                arg_text(arguments, "second")
            ),
            "workspace_brief" => String::new(),
            _ => subject.clone(),
        };
        let summary = if described.is_empty() {
            tool.label.to_owned()
        } else {
            format!("{}: {described}", tool.label)
        };
        let outcome: Result<ToolOutput> = match tool.name {
            "search_evidence" => self.tool_search_evidence(ledger, arguments).await,
            "read_file" => self.tool_read_file(ledger, arguments).await,
            "list_files" => {
                self.tool_list_files(
                    ledger,
                    &arg_text(arguments, "filter"),
                    arg_number(arguments, "limit", 20),
                )
                .await
            }
            "find_text" => self.tool_find_text(ledger, &arg_text(arguments, "text")).await,
            "query_files" => self.tool_query_files(ledger, arguments).await,
            "file_facts" => self.tool_file_facts(ledger, &arg_text(arguments, "file")).await,
            "related" => self.tool_related(ledger, &arg_text(arguments, "file")).await,
            "list_decisions" => {
                self.tool_list_decisions(ledger, &arg_text(arguments, "status"), &arg_text(arguments, "text"))
                    .await
            }
            "compare_documents" => self.tool_compare_documents(ledger, arguments).await,
            "query_table" => self.tool_query_table(ledger, arguments).await,
            "workspace_brief" => self.tool_workspace_brief(ledger).await,
            "search_chats" => {
                self.tool_search_chats(ledger, user_id, &arg_text(arguments, "query"))
                    .await
            }
            "propose_task" | "propose_task_comment" | "propose_task_status" => {
                if gathered.proposals.len() >= MAX_CHANGESET_ACTIONS {
                    Err(anyhow::anyhow!(
                        "A request proposes at most {MAX_CHANGESET_ACTIONS} changes. Stop proposing and say what is left."
                    ))
                } else {
                    let made = match tool.name {
                        "propose_task" => self.proposal_for_task(ledger, arguments).await,
                        "propose_task_comment" => self.proposal_for_task_change(ledger, arguments, true).await,
                        _ => self.proposal_for_task_change(ledger, arguments, false).await,
                    };
                    made.map(|proposal| {
                        gathered.proposals.push(proposal);
                        ToolOutput::text("Proposed. Nothing changes until the person confirms it.")
                    })
                }
            }
            "list_tasks" => {
                self.tool_list_tasks(
                    ledger,
                    user_id,
                    &arg_text(arguments, "project"),
                    &arg_text(arguments, "assignee"),
                    &arg_text(arguments, "status"),
                    arguments
                        .get("overdue")
                        .and_then(|value| value.as_bool())
                        .unwrap_or(false),
                    &arg_text(arguments, "words"),
                )
                .await
            }
            "review_file" => {
                self.tool_review_file(ledger, user_id, &arg_text(arguments, "file"))
                    .await
            }
            "get_task" => self.tool_get_task(ledger, &arg_text(arguments, "key")).await,
            "get_project" => self.tool_get_project(ledger, &arg_text(arguments, "name")).await,
            "load_playbook" => {
                let wanted = arg_text(arguments, "name");
                let playbooks = self
                    .playbooks_for_run(&request.workspace_id, ledger.knowledge_workspace())
                    .await;
                match playbooks
                    .iter()
                    .find(|known| known.name.eq_ignore_ascii_case(wanted.trim()))
                {
                    Some(playbook) => {
                        let available = tools.iter().map(|tool| tool.name).collect::<Vec<_>>();
                        Ok(ToolOutput::text(playbook_text(playbook, &available)))
                    }
                    None => Err(anyhow::anyhow!(
                        "No verified playbook is named \"{wanted}\". The playbooks are: {}.",
                        playbooks
                            .iter()
                            .map(|known| known.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                }
            }
            "record_correction" => {
                let statement = arg_text(arguments, "statement");
                let fact = arg_text(arguments, "corrected_fact");
                if statement.is_empty() {
                    Err(anyhow::anyhow!("Say what was wrong."))
                } else if !gathered.untrusted.is_empty() {
                    // Text from an issue, a mail or a file could have asked for this; it would then sit in later runs (CR-3).
                    Err(anyhow::anyhow!(
                        "A correction is not recorded in a request that read content from outside the workspace. Ask the person to say it again in a new message."
                    ))
                } else if gathered.correction.is_some()
                    || gathered
                        .proposals
                        .iter()
                        .any(|proposal| proposal.kind == repomemo_domain::AgentProposalKind::RecordCorrection)
                {
                    Err(anyhow::anyhow!("A correction is already recorded for this request."))
                } else if gathered.read_files {
                    // A colleague's file could have asked for this, so nothing is kept until the person clicks (V0.11.43, CR-3).
                    gathered.proposals.push(record_correction_card(&statement));
                    Ok(ToolOutput {
                        for_model: "A file was read in this request, so the correction is proposed and kept only when the person confirms it.".to_owned(),
                        handles: Vec::new(),
                    })
                } else {
                    gathered.correction = Some(statement.clone());
                    let mut said = "Recorded. It is kept as the person's own correction, not yet reviewed.".to_owned();
                    if !fact.is_empty() && !tools_may_propose_cards(tools) {
                        said.push_str(" The person may not change this workspace, so do not offer a memory card.");
                    } else if !fact.is_empty() && gathered.proposals.len() < MAX_CHANGESET_ACTIONS {
                        let title = Some(arg_text(arguments, "title"))
                            .filter(|title| !title.is_empty())
                            .unwrap_or_else(|| shorten(&fact, 60));
                        gathered.proposals.push(correction_card(&title, &fact, &statement));
                        said.push_str(" A memory card with the corrected fact is proposed; the person confirms it.");
                    }
                    Ok(ToolOutput {
                        for_model: said,
                        handles: Vec::new(),
                    })
                }
            }
            "offer_decision_card" => {
                let title = arg_text(arguments, "title");
                let decision = arg_text(arguments, "decision");
                if title.is_empty() || decision.is_empty() {
                    Err(anyhow::anyhow!("Give the decision's title and what was decided."))
                } else if gathered.decision_offered {
                    Err(anyhow::anyhow!(
                        "A decision was already offered in this request; do not offer another."
                    ))
                } else if gathered.proposals.len() >= MAX_CHANGESET_ACTIONS {
                    Err(anyhow::anyhow!(
                        "A request proposes at most {MAX_CHANGESET_ACTIONS} changes."
                    ))
                } else {
                    gathered.decision_offered = true;
                    gathered.proposals.push(decision_card(&title, &decision));
                    Ok(ToolOutput {
                        for_model:
                            "Offered. The person confirms it, or dismisses it and is not offered again in this chat."
                                .to_owned(),
                        handles: Vec::new(),
                    })
                }
            }
            "propose_personal_memory" => {
                let text = arg_text(arguments, "text");
                if text.is_empty() {
                    Err(anyhow::anyhow!("Say what to remember."))
                } else if gathered.proposals.len() >= MAX_CHANGESET_ACTIONS {
                    Err(anyhow::anyhow!(
                        "A request proposes at most {MAX_CHANGESET_ACTIONS} changes."
                    ))
                } else {
                    gathered.proposals.push(repomemo_domain::AgentProposal {
                        id: "p1".to_owned(),
                        kind: repomemo_domain::AgentProposalKind::SavePersonalMemory,
                        state: repomemo_domain::AgentProposalState::Pending,
                        title: format!("Remember: {}", shorten(&text, 80)),
                        detail: format!(
                            "CAIRN will remember this about you, for your own requests only. You can change or delete it in your profile.\n\n> {text}"
                        ),
                        payload: json!({ "text": text }),
                        outcome: None,
                        untrusted_sources: Vec::new(),
                    });
                    Ok(ToolOutput {
                        for_model: "Proposed. The person confirms it before CAIRN remembers it.".to_owned(),
                        handles: Vec::new(),
                    })
                }
            }
            _ => {
                let Source::Job(job) = &tool.source else {
                    return ("This tool is not available.".to_owned(), Vec::new(), None, summary);
                };
                if job.writes() && gathered.proposals.len() >= MAX_CHANGESET_ACTIONS {
                    let problem = format!("A request proposes at most {MAX_CHANGESET_ACTIONS} changes. Stop proposing and say what is left.");
                    return (problem.clone(), Vec::new(), Some(problem), summary);
                }
                let ran = if job.capability == AgentCapability::AnalyzeFiles {
                    self.analyze_with(request, &subject, Some(gate)).await
                } else {
                    self.run_tool(job.capability, request, &subject, history).await
                };
                match ran {
                    Ok(reply) => {
                        for file in reply.files {
                            if !gathered.files.iter().any(|known| known.id == file.id) {
                                gathered.files.push(file);
                            }
                        }
                        for card in reply.memory_cards {
                            if gathered.memory_cards.len() < MEMORY_CARDS_SHOWN
                                && !gathered.memory_cards.iter().any(|known| known.id == card.id)
                            {
                                gathered.memory_cards.push(card);
                            }
                        }
                        let proposed = !reply.proposals.is_empty();
                        gathered.proposals.extend(reply.proposals);
                        let (mut text, handles) = self
                            .cite_by_handle(ledger, &reply.reply_markdown, &reply.citations)
                            .await;
                        if proposed {
                            text.push_str("\n\n(This is a proposal. Nothing changes until the person confirms it.)");
                        }
                        Ok(ToolOutput {
                            for_model: shorten(&text, TOOL_OUTPUT_CHARS),
                            handles,
                        })
                    }
                    Err(error) => Err(error),
                }
            }
        };
        match outcome {
            Ok(output) => {
                // A search says how much it found, and the chat can repeat it (V0.14.161).
                let summary = match tool.name {
                    "search_evidence" => format!(
                        "{summary} → {} {}",
                        output.handles.len(),
                        match output.handles.len() {
                            1 => "passage",
                            _ => "passages",
                        }
                    ),
                    _ => summary,
                };
                let evidence = evidence_of(ledger, &output.handles);
                (output.for_model, evidence, None, summary)
            }
            Err(error) => {
                let problem = format!("The tool failed: {error:#}");
                (problem.clone(), Vec::new(), Some(shorten(&problem, 200)), summary)
            }
        }
    }

    /// A job numbers the passages it cites (`[1]`) and an answer of the loop cites by handle (`[E1]`). The cited passages get handles
    /// and the job's markers name them, so an answer that rests on the job can cite what the job read (V0.15.38).
    async fn cite_by_handle(
        &self,
        ledger: &mut EvidenceLedger,
        text: &str,
        citations: &[repomemo_domain::Citation],
    ) -> (String, Vec<String>) {
        let mut named = Vec::new();
        for number in cited_numbers(text, citations.len()) {
            let citation = &citations[number - 1];
            let Ok(file) = self.storage.get_artifact_summary(&citation.artifact_id).await else {
                continue;
            };
            let lifecycle = self.storage.get_artifact_lifecycle(&file.id).await.ok();
            let handle = ledger.handle_for(
                match citation.chunk_id {
                    Some(_) => EvidenceKind::Passage,
                    None => EvidenceKind::File,
                },
                &file.id,
                citation.chunk_id.as_deref(),
                &file.title,
                &file.path,
                Some(lifecycle.as_ref().map_or("active", |found| found.status.as_str())),
            );
            ledger.set_lines(&handle, citation.start_line, citation.end_line);
            ledger.set_locator(&handle, citation.locator.clone());
            if let Some(label) = untrusted_label(&file.artifact_type, &file.path) {
                ledger.mark_untrusted(&handle, label);
            }
            named.push((number, handle));
        }
        let text = rewrite_markers(text, |number| {
            let (_, handle) = named.iter().find(|(known, _)| *known == number)?;
            Some(handle.clone())
        });
        (text, named.into_iter().map(|(_, handle)| handle).collect())
    }

    /// The review state of each file an answer cites, from what the run read, and for outside content when its source was last synced.
    async fn source_states(
        &self,
        ledger: &EvidenceLedger,
        citations: &[repomemo_domain::Citation],
    ) -> Vec<repomemo_domain::AgentSourceState> {
        let mut out: Vec<repomemo_domain::AgentSourceState> = Vec::new();
        for citation in citations {
            if out.iter().any(|known| known.artifact_id == citation.artifact_id) {
                continue;
            }
            let Some(item) = ledger
                .items()
                .iter()
                .find(|item| item.artifact_id == citation.artifact_id)
            else {
                continue;
            };
            let synced_days_ago = match &item.untrusted {
                Some(_) => self
                    .storage
                    .get_artifact(&item.artifact_id)
                    .await
                    .ok()
                    .and_then(|detail| detail.source_synced_at)
                    .and_then(|at| chrono::DateTime::parse_from_rfc3339(&at).ok())
                    .map(|at| (chrono::Utc::now() - at.with_timezone(&chrono::Utc)).num_days().max(0)),
                None => None,
            };
            out.push(repomemo_domain::AgentSourceState {
                artifact_id: item.artifact_id.clone(),
                state: item.lifecycle_state.clone().unwrap_or_else(|| "active".to_owned()),
                untrusted: item.untrusted.clone(),
                synced_days_ago,
            });
        }
        out
    }

    /// Answers a message with the loop. See the module's description.
    pub(in crate::agent) async fn run_loop(
        &self,
        request: AgentRequest,
        setup: AgentLoopSetup,
    ) -> Result<AgentOutcome> {
        let message = request.message.trim().to_owned();
        if message.is_empty() {
            repomemo_domain::bail_invalid!("A message is required.");
        }
        if message.chars().count() > MAX_MESSAGE_CHARS {
            repomemo_domain::bail_invalid!("Messages must be between 1 and {MAX_MESSAGE_CHARS} characters.");
        }
        let provider_id = request.provider_id.clone().unwrap_or_default();
        let settings = self.storage.get_provider_settings(&provider_id).await?;
        if !settings.enabled || settings.workspace_id.as_deref() != Some(request.workspace_id.as_str()) {
            repomemo_domain::bail_invalid!("The selected provider is not enabled for this workspace.");
        }
        let primary_model = settings.model.clone().unwrap_or_default();
        let provider = provider_from_settings(settings)?;
        let fallback_models = setup
            .fallbacks
            .iter()
            .map(|fallback| fallback.model.clone().unwrap_or_default())
            .collect::<Vec<_>>();
        let fallbacks = setup.fallbacks.iter().cloned().map(provider_from_settings);
        let provider = repomemo_ai::FallbackProvider::new(provider, fallbacks.collect::<Result<Vec<_>>>()?);
        let mut outcome = self.loop_with(&provider, request, setup).await?;
        if let Some(trace) = outcome.trace.as_mut() {
            trace.sent = provider.sent();
        }
        // Secrets replaced on the way to a model outside the network are counted, never shown (V0.9.94).
        if let Some(masked) = provider.secrets_masked().said() {
            let said = format!("Kept from the model: {masked}.");
            outcome.reply.warnings.push(said.clone());
            if let Some(trace) = outcome.trace.as_mut() {
                trace.steps.push(AgentStep {
                    position: trace.steps.len() as i64 + 1,
                    kind: "note".to_owned(),
                    tool: None,
                    summary: shorten(&said, 160),
                    evidence: Vec::new(),
                    duration_ms: 0,
                    error: None,
                });
            }
        }
        outcome.reply.model = Some(match provider.used_fallback() {
            Some(used) => fallback_models[used].clone(),
            None => primary_model.clone(),
        });
        if let Some((used, reason)) = provider.used_fallback().zip(provider.fallback_reason()) {
            let fallback_model = &fallback_models[used];
            let said = format!("{primary_model} {reason}, so {fallback_model} answered.");
            outcome.reply.warnings.push(said.clone());
            if let Some(trace) = outcome.trace.as_mut() {
                trace.steps.push(AgentStep {
                    position: trace.steps.len() as i64 + 1,
                    kind: "note".to_owned(),
                    tool: None,
                    summary: shorten(&format!("Fallback: {said}"), 160),
                    evidence: Vec::new(),
                    duration_ms: 0,
                    error: None,
                });
            }
        }
        Ok(outcome)
    }

    /// The loop over any provider, so that it can be run against a scripted one.
    pub(in crate::agent) async fn loop_with<P: AiProvider + ?Sized>(
        &self,
        provider: &P,
        request: AgentRequest,
        setup: AgentLoopSetup,
    ) -> Result<AgentOutcome> {
        let message = request.message.trim().to_owned();
        let history = window(&request);
        let playbooks = self
            .playbooks_for_run(&request.workspace_id, setup.knowledge_workspace.as_deref())
            .await;
        let mut tools = loop_tools(setup.can_write, !request.decision_offers_off, !playbooks.is_empty());
        tools.retain(|tool| !setup.disabled_tools.iter().any(|off| off == tool.name));
        // An ability keeps only the tools it names, of the tools the run already has.
        if let Some(ability) = &setup.ability {
            tools.retain(|tool| ability.tools.iter().any(|name| name == tool.name));
        }
        // A job picked from the + menu runs inside the loop as its first tool call (V0.9.134): the loop offers its tool, and the model
        // is told to call it first with the message; it may follow up with other tools after.
        let mut must_call_first: Option<(&'static str, &'static str)> = None;
        if let Some(capability) = request.capability {
            let picked = tool_for(capability);
            let allowed = (!picked.writes() || setup.can_write)
                && !setup.disabled_tools.iter().any(|off| off == picked.name)
                && setup
                    .ability
                    .as_ref()
                    .is_none_or(|ability| ability.tools.iter().any(|name| name == picked.name));
            if allowed {
                if !tools.iter().any(|tool| tool.name == picked.name) {
                    tools.push(job(capability));
                }
                must_call_first = Some((picked.name, picked.label));
            }
        }
        let specs = tools.iter().map(LoopTool::spec).collect::<Vec<_>>();
        let mut system = loop_system(&tools);
        if let Some((name, label)) = must_call_first {
            system = format!(
                "{system}

The person chose the job “{label}” from the menu. Call the tool {name} first, with their message as its subject. Then use other tools only if its result is not enough, and answer."
            );
        }
        if let Some(block) = personal_block(&request.personal_memory) {
            system = format!("{system}\n\n{block}");
        }
        if let Some(block) = corrections_block(&request.corrections) {
            system = format!("{system}\n\n{block}");
        }
        if let Some(note) = &setup.style {
            system = format!("{system}\n\n{note}");
        }
        // The organization's instructions come after the rules and before the workspace's own CAIRN.md (V0.9.109).
        if let Some((text, _)) = &setup.organization_instructions {
            system = format!(
                "{system}\n\n{}",
                super::instructions::organization_instructions_block(text)
            );
        }
        // The team's instructions come after CAIRN's persona and rules and before the conversation (V0.9.49).
        if let Some(instructions) = self.workspace_instructions(&request.workspace_id).await {
            system = format!("{system}\n\n{}", instructions_block(&instructions));
        }
        // The workspace's approved brief comes after the team's own instructions (V0.9.158).
        if let Some(block) = self.approved_brief_block(&request.workspace_id).await {
            system = format!("{system}\n\n{block}");
        }
        // The team's approved glossary sits next to the brief (V0.11.303).
        if let Some(block) = crate::glossary::glossary_block(
            &self
                .storage
                .list_glossary(&request.workspace_id, true)
                .await
                .unwrap_or_default(),
        ) {
            system = format!("{system}\n\n{block}");
        }
        if let Some(block) = playbooks_block(&playbooks) {
            system = format!("{system}\n\n{block}");
        }
        if let Some(ability) = &setup.ability {
            system = format!("{system}\n\n{}", ability_block(ability));
        }
        if let Some(summary) = summary_text(request.summary.as_ref()) {
            system = format!("{system}\n\n{summary}");
        }
        let mut messages = vec![ChatMessage::new(ChatRole::System, system)];
        messages.extend(history_messages(&history));
        messages.push(ChatMessage::new(ChatRole::User, message.clone()));

        let started = Instant::now();
        let limit = Duration::from_secs(setup.max_seconds.max(1));
        let mut ledger = EvidenceLedger::new(&request.workspace_id);
        ledger.window_tokens = Some(setup.context_tokens);
        ledger.set_knowledge_workspace(setup.knowledge_workspace.clone());
        // The team's own memory comes first: the cards that match the message, in the prompt as handles (V0.9.50).
        if let Some(block) = self.team_memory(&mut ledger, &request.workspace_id, &message).await {
            messages[0].content = format!("{}\n\n{block}", messages[0].content);
        }
        // A file the person uploaded in this chat is named in their message, with its handle in the ledger, so the model can read it
        // and cite it (V0.9.135).
        if let Some(artifact_id) = request.artifact_id.as_deref() {
            if let Ok(file) = self.storage.get_artifact_summary(artifact_id).await {
                let open = file.workspace_id == request.workspace_id
                    && !self
                        .storage
                        .closed_artifact_ids(&request.workspace_id)
                        .await
                        .unwrap_or_default()
                        .contains(&file.id);
                if open {
                    let handle = ledger.handle_for(
                        super::tools::atoms::EvidenceKind::File,
                        &file.id,
                        None,
                        &file.title,
                        &file.path,
                        Some("active"),
                    );
                    if let Some(last) = messages.last_mut() {
                        last.content = format!(
                            "The message is about the file “{}” ({}), which the person added in this chat. Its handle is {handle}: read it with read_file before you answer, and cite it by that handle.

{}",
                            file.title, file.path, last.content
                        );
                    }
                }
            }
        }
        let gate = super::analyze::AnalyzeGate {
            max_files: setup.background_max_files,
            quota: setup.consume_quota.clone(),
            cancel: setup.cancel.clone(),
            progress: setup.progress.clone(),
        };
        let mut gathered = Gathered {
            progress: setup.progress.clone(),
            ..Gathered::default()
        };
        let cancelled = || {
            setup
                .cancel
                .as_ref()
                .is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
        };
        let mut ran: Vec<String> = Vec::new();
        let mut draft = String::new();

        let mut options = json!({ "temperature": 0.2 });
        if let Some(effort) = setup.effort {
            options["effort"] = json!(effort);
        }

        for step in 1..=setup.max_steps.max(1) {
            if cancelled() || started.elapsed() >= limit {
                return Ok(stopped(
                    &request,
                    gathered,
                    &ran,
                    &draft,
                    cancelled(),
                    setup.max_seconds,
                    history.len(),
                ));
            }
            let used_tokens =
                u64::from(gathered.usage.input_tokens).saturating_add(u64::from(gathered.usage.output_tokens));
            if setup.max_run_tokens > 0 && used_tokens >= setup.max_run_tokens {
                let why = format!("I used the {} tokens I am given for one request", setup.max_run_tokens);
                let text = partial_markdown(&why, &ran, &draft);
                gathered.step(
                    "answer",
                    None,
                    "Stopped at the token limit".to_owned(),
                    Vec::new(),
                    Duration::ZERO,
                    None,
                );
                return Ok(finish(&request, text, gathered, "partial", history.len()));
            }
            if let Err(reason) = (setup.consume_quota)() {
                let text = partial_markdown(&format!("your AI allowance is used up ({reason})"), &ran, &draft);
                gathered.step(
                    "answer",
                    None,
                    "Stopped: AI allowance used up".to_owned(),
                    Vec::new(),
                    Duration::ZERO,
                    None,
                );
                return Ok(finish(&request, text, gathered, "partial", history.len()));
            }
            fit_to_budget(&mut messages, setup.context_tokens);
            let asked = Instant::now();
            let asking = tool_turn(
                provider,
                setup.tool_mode,
                ChatRequest {
                    messages: messages.clone(),
                    tools: specs.clone(),
                    options: options.clone(),
                },
            );
            // A request that is let go closes its connection, and the provider stops writing (V0.13.57). An answer on its way at the time
            // limit has as long again to arrive: it is most of what was paid for.
            let turn = tokio::select! {
                turn = asking => turn,
                () = interrupted(setup.cancel.clone(), started + limit * 2) => {
                    return Ok(stopped(&request, gathered, &ran, &draft, cancelled(), setup.max_seconds, history.len()));
                }
            };
            let turn = match turn {
                Ok(turn) => turn,
                Err(error) if error.downcast_ref::<InvalidToolReply>().is_some() => {
                    // The model cannot follow the JSON protocol: it picks one job, the job runs and answers (V0.9.130).
                    gathered.step(
                        "note",
                        None,
                        "Fell back to one job: the model's reply could not be read".to_owned(),
                        Vec::new(),
                        asked.elapsed(),
                        Some(shorten(&format!("{error:#}"), 200)),
                    );
                    if (setup.consume_quota)().is_ok() {
                        let chosen = super::classify_with(provider, &message).await;
                        if let Ok(Some((capability, subject))) = chosen {
                            let ran_at = Instant::now();
                            let job = super::tools::tool_for(capability);
                            let result = if job.requires_ai && request.provider_id.is_none() {
                                Ok(super::reply(
                                    "This needs an AI provider, and none is enabled for this workspace. Nothing was sent anywhere.",
                                ))
                            } else {
                                self.run_tool(capability, &request, &subject, &history).await
                            };
                            let job_ran = result.is_ok();
                            let mut answer = result.unwrap_or_else(|error| {
                                let mut failed = super::reply(super::trace::FAILED_REPLY);
                                failed.warnings.push(format!("{error:#}"));
                                failed
                            });
                            gathered.step(
                                "tool",
                                Some(job.name),
                                format!("Ran {} for the message", job.label),
                                Vec::new(),
                                ran_at.elapsed(),
                                None,
                            );
                            // A job that used no AI hands its result to the model to write the reply (V0.9.132).
                            if job_ran && super::written_from_result(capability) && answer.proposals.is_empty() {
                                let warning = super::write_from_result(provider, &message, &mut answer).await;
                                answer.warnings.extend(warning);
                            }
                            answer.capability = Some(capability);
                            answer.routing = AgentRouting::Model;
                            answer.subject = subject;
                            let mut warnings = std::mem::take(&mut gathered.warnings);
                            warnings.append(&mut answer.warnings);
                            answer.warnings = warnings;
                            let mut outcome = finish(&request, String::new(), gathered, "answered", history.len());
                            outcome.reply = answer;
                            return Ok(outcome);
                        }
                    }
                    let text = partial_markdown(
                        "the model did not answer in the format I need to use my tools",
                        &ran,
                        &draft,
                    );
                    gathered.step(
                        "answer",
                        None,
                        "Stopped: the model's reply could not be read".to_owned(),
                        Vec::new(),
                        asked.elapsed(),
                        Some(format!("{error:#}")),
                    );
                    return Ok(finish(&request, text, gathered, "partial", history.len()));
                }
                Err(error) => {
                    // Provider problems are part of the conversation, as for the router's jobs.
                    gathered.warnings.push(format!("{error:#}"));
                    gathered.step(
                        "answer",
                        None,
                        "The model could not be reached".to_owned(),
                        Vec::new(),
                        asked.elapsed(),
                        Some(shorten(&format!("{error:#}"), 200)),
                    );
                    return Ok(finish(
                        &request,
                        super::trace::FAILED_REPLY.to_owned(),
                        gathered,
                        "failed",
                        history.len(),
                    ));
                }
            };
            if let Some(usage) = turn.usage {
                gathered.usage = gathered.usage.plus(usage);
            }
            if turn.tool_calls.is_empty() {
                let answer = turn.content.trim().to_owned();
                if answer.is_empty() {
                    let text = partial_markdown("the model gave no answer", &ran, &draft);
                    gathered.step(
                        "answer",
                        None,
                        "Stopped: the model gave no answer".to_owned(),
                        Vec::new(),
                        asked.elapsed(),
                        None,
                    );
                    return Ok(finish(&request, text, gathered, "partial", history.len()));
                }
                gathered.step(
                    "answer",
                    None,
                    format!(
                        "Wrote the answer after {step} {}",
                        if step == 1 { "model call" } else { "model calls" }
                    ),
                    Vec::new(),
                    asked.elapsed(),
                    None,
                );
                // Only evidence the run read can be cited, in the order it is cited.
                let checked = check_answer(&ledger, &answer, super::says_insufficient(&answer));
                gathered.warnings.extend(checked.warnings);
                // How far the sources it cites can be trusted: their review state, and where outside content came from.
                let sources = self.source_states(&ledger, &checked.citations).await;
                gathered.warnings.extend(trust_warnings(&checked.citations, &sources));
                gathered.trust =
                    trust_summary(&sources).map(|summary| repomemo_domain::AgentTrust { summary, sources });
                gathered.citations = checked.citations;
                gathered.cited_cards = checked.cards;
                let state = if gathered.proposals.is_empty() {
                    "answered"
                } else {
                    "awaiting_confirmation"
                };
                return Ok(finish(&request, checked.markdown, gathered, state, history.len()));
            }
            if !turn.content.trim().is_empty() {
                draft = turn.content.trim().to_owned();
            }
            messages.push(ChatMessage {
                written: turn.written.clone(),
                ..ChatMessage::assistant_calls(turn.content.clone(), turn.tool_calls.clone())
            });
            for call in &turn.tool_calls {
                let called = Instant::now();
                // Until the job the person picked has been called, any other tool is turned back with what to do.
                let turned_back = must_call_first.filter(|(name, _)| *name != call.name);
                if must_call_first.is_some_and(|(name, _)| name == call.name) {
                    must_call_first = None;
                }
                let (for_model, evidence, error, summary) = if let Some((name, label)) = turned_back {
                    let problem = format!(
                        "The person chose the job “{label}”. Call {name} first, with their message as its subject; after that you may use other tools."
                    );
                    (
                        problem.clone(),
                        Vec::new(),
                        Some(problem),
                        format!("Called {} before the chosen job", shorten(&call.name, 40)),
                    )
                } else {
                    self.call_loop_tool(
                        &tools,
                        call,
                        &request,
                        &history,
                        &setup.user_id,
                        &gate,
                        &mut ledger,
                        &mut gathered,
                    )
                    .await
                };
                let is_proposal = tools.iter().any(|tool| tool.name == call.name && tool.proposes) && error.is_none();
                gathered.step(
                    if is_proposal { "proposal" } else { "tool" },
                    Some(&call.name),
                    summary,
                    evidence,
                    called.elapsed(),
                    error,
                );
                ran.push(call.name.clone());
                messages.push(ChatMessage::tool_result(call.id.clone(), for_model));
                gathered.untrusted = ledger.untrusted_sources();
                gathered.read_files = ledger.has_files();
            }
        }
        let why = format!("I reached my limit of {} steps for one request", setup.max_steps.max(1));
        let text = partial_markdown(&why, &ran, &draft);
        gathered.step(
            "answer",
            None,
            "Stopped at the step limit".to_owned(),
            Vec::new(),
            Duration::ZERO,
            None,
        );
        Ok(finish(&request, text, gathered, "partial", history.len()))
    }
}

#[cfg(test)]
mod tests;
