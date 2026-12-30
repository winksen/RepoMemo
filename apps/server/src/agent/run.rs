//! One message answered by CAIRN. `run_message` is the order of the steps: the chat, the model, what the run may do, the budgets,
//! the run, then the reply made fit to show, stored and traced. Each step is a function below it.

use chrono::{DateTime, Utc};
use repomemo_api::{AgentLoopSetup, AgentOutcome, RunTrace};
use repomemo_domain::AgentReply;
use repomemo_storage::CairnPreferences;

use super::*;
use crate::run_reservation::RunReservation;

/// The message being answered, by whom and where.
struct Asked<'a> {
    state: &'a AppState,
    subject: &'a AuthenticatedSubject,
    workspace_id: &'a str,
    role: WorkspaceRole,
    message: AgentMessage,
    live: LiveHooks,
}

impl Asked<'_> {
    /// Whether the person is an administrator to the budgets and limits of the workspace.
    fn by_administrator(&self) -> bool {
        self.subject.is_system_admin || matches!(self.role, WorkspaceRole::Owner | WorkspaceRole::Admin)
    }
}

/// Answers one message and stores the exchange: the work of the synchronous route and of a live run alike.
pub(crate) async fn run_message(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: String,
    request: AgentMessageRequest,
    live: LiveHooks,
) -> Result<AgentTurnResponse, ApiError> {
    let role = require_workspace_read(state, subject, &workspace_id).await?;
    // CAIRN answers in a workspace only once an administrator approved its brief (V0.9.157): chats, old and new, and routines alike.
    crate::cairn_brief::require_ready(state, &workspace_id).await?;
    let existing = chat_of_workspace(state, subject, &workspace_id, request.conversation_id.as_deref()).await?;
    let all_workspaces = existing
        .as_ref()
        .map_or(request.all_workspaces, |conversation| conversation.all_workspaces);
    let requested_model = request.model_id.filter(|id| !id.trim().is_empty());
    let asked = Asked {
        state,
        subject,
        workspace_id: &workspace_id,
        role,
        message: AgentMessage {
            message: request.message,
            capability: request.capability,
            artifact_id: request.artifact_id,
            artifact_ids: request.artifact_ids,
        },
        live,
    };
    let run = prepare(
        &asked,
        existing.as_ref(),
        requested_model.as_deref(),
        request.all_workspaces,
    )
    .await?;
    let started_at = Utc::now();
    let mut reservation: Option<RunReservation> = None;
    let outcome = if let Some(reply) = run.refusal {
        without_a_run(reply)
    } else if all_workspaces {
        // Across workspaces the chat only looks things up, with no AI: each result is labelled with its own workspace (V0.9.60).
        without_a_run(
            all_workspaces_reply(
                state,
                subject,
                &workspace_id,
                &asked.role,
                &asked.message.message,
                run.chosen_model.as_deref(),
            )
            .await?,
        )
    } else {
        // From here the model may be called: the run is reserved, so the budgets count it and the person has only this one
        // unfinished (V0.11.235). Dropping the request on the way releases it in the guard.
        if run.used.provider_id.is_some() && !asked.live.read_only {
            reservation = Some(RunReservation::take(state, &subject.user_id, &workspace_id).await?);
        }
        state
            .core
            .run_agent_with(run.request, run.setup)
            .await
            .map_err(map_core_error)?
    };
    let reply = fit_to_show(&asked, outcome.reply, &run.facts).await?;
    let (conversation_id, turn) = store_exchange(
        &asked,
        existing,
        requested_model.as_deref(),
        all_workspaces,
        &reply,
        outcome.correction,
    )
    .await?;
    let ended_at = Utc::now();
    let elapsed_ms = (ended_at - started_at).num_milliseconds().max(0);
    let trace = finished_trace(&asked.message, &reply, outcome.trace, elapsed_ms, &run.facts);
    record_run(
        &asked,
        &conversation_id,
        &turn.id,
        run.used,
        trace,
        (started_at, ended_at),
    )
    .await;
    // The run is stored, so its real tokens count and the reservation is released.
    if let Some(held) = reservation.take() {
        held.finish().await;
    }
    if reply.generated {
        record_answered(&asked).await;
    }
    Ok(AgentTurnResponse {
        conversation: owned_conversation(state, subject, &conversation_id).await?,
        turn,
    })
}

/// The chat a message goes to, when it names one: the person's own, in this workspace.
pub(super) async fn chat_of_workspace(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
    conversation_id: Option<&str>,
) -> Result<Option<AgentConversation>, ApiError> {
    let Some(conversation_id) = conversation_id else {
        return Ok(None);
    };
    let conversation = owned_conversation(state, subject, conversation_id).await?;
    if conversation.workspace_id != workspace_id {
        return Err(conversation_not_found());
    }
    Ok(Some(conversation))
}

/// A message ready to be answered: every rule was read and every budget checked, and no model was asked yet.
struct PreparedRun {
    /// Said instead of a run: a job that was turned off, or an ability that cannot start.
    refusal: Option<AgentReply>,
    request: AgentRequest,
    setup: Option<AgentLoopSetup>,
    chosen_model: Option<String>,
    facts: RunFacts,
    used: UsedModel,
}

async fn prepare(
    asked: &Asked<'_>,
    existing: Option<&AgentConversation>,
    requested_model: Option<&str>,
    all_workspaces: bool,
) -> Result<PreparedRun, ApiError> {
    let (storage, message) = (&asked.state.storage, &asked.message);
    // What goes with the question comes from the stored conversation, never
    // from the request, so a client cannot make the assistant "remember" text.
    let turns = match existing {
        Some(conversation) => storage
            .list_agent_turns(&conversation.id)
            .await
            .map_err(map_storage_error)?,
        None => Vec::new(),
    };
    // The person's own preferences (V0.9.114): settings they chose, read into their own runs only.
    let preferences = storage
        .effective_cairn_preferences(&asked.subject.user_id, asked.workspace_id)
        .await
        .unwrap_or_default();
    let chosen_model = choose_model(asked, requested_model, existing, &preferences).await?;
    let model = answering_model(asked, chosen_model.as_deref()).await?;
    let rules = workspace_rules(asked).await?;
    // Worked out here, while the model is at hand; said only under an answer that needed more (V0.11.315).
    let tip = model
        .provider
        .as_ref()
        .and_then(|provider| tools_tip(provider, preferences.mode.as_deref() == Some("jobs")));
    let mut setup = loop_setup(asked, model.provider.as_ref(), &rules, &preferences).await;
    let ability = if message.capability.is_none() && !all_workspaces {
        start_ability(asked, &mut setup).await?
    } else {
        AbilityStart::default()
    };
    let (provider_id, ai_unavailable_reason) =
        allowed_provider(asked, model.provider, existing, setup.is_some()).await?;
    let request = AgentRequest {
        ai_unavailable_reason,
        ..agent_request(asked, existing, &turns, provider_id.clone(), model.context_tokens).await
    };
    // A job asked for from the + menu that was turned off is refused before it runs.
    let refusal = message
        .capability
        .and_then(|capability| switched_off_reply(&rules.tools_off, capability))
        .or(ability.refusal);
    let used_a_model = provider_id.is_some();
    Ok(PreparedRun {
        refusal,
        facts: RunFacts {
            had_personal_memory: !request.personal_memory.is_empty(),
            instructions_version: rules.instructions.map(|(_, version)| version),
            ability: ability.ran,
            tools_off: rules.tools_off,
            model_notice: model.notice,
            tools_tip: tip,
            model_name: model.name.clone(),
        },
        used: UsedModel {
            provider_id,
            name: model.name.filter(|_| used_a_model),
            tool_mode: model.tool_mode.filter(|_| used_a_model),
            catalog_id: model.catalog_id,
        },
        request,
        setup,
        chosen_model,
    })
}

/// The model of the chat: the one the person picks now, else the one the chat has, else their preferred model of the workspace while
/// it is offered there. A picked model that is not offered here is refused; one the chat has that is no longer offered is replaced by
/// what the workspace resolves, with a note (V0.9.86).
async fn choose_model(
    asked: &Asked<'_>,
    requested: Option<&str>,
    existing: Option<&AgentConversation>,
    preferences: &CairnPreferences,
) -> Result<Option<String>, ApiError> {
    if let Some(model_id) = requested {
        if !is_offered(asked, model_id).await? {
            return Err(ApiError::bad_request("That model is not offered in this workspace."));
        }
        return Ok(Some(model_id.to_owned()));
    }
    if let Some(model_id) = existing.and_then(|conversation| conversation.model_id.clone()) {
        return Ok(Some(model_id));
    }
    match preferences.models.get(asked.workspace_id) {
        Some(preferred) if is_offered(asked, preferred).await? => Ok(Some(preferred.clone())),
        _ => Ok(None),
    }
}

async fn is_offered(asked: &Asked<'_>, model_id: &str) -> Result<bool, ApiError> {
    let offered = asked
        .state
        .storage
        .offered_text_model_ids_for(asked.workspace_id, Some(role_name(&asked.role)))
        .await
        .map_err(map_storage_error)?;
    Ok(offered.iter().any(|offered| offered == model_id))
}

/// The model the workspace resolves for the chat, and what the run says and records of it.
struct AnsweringModel {
    provider: Option<ProviderSettings>,
    /// Said in the answer when the workspace's own model is not the one that answers.
    notice: Option<String>,
    context_tokens: Option<u32>,
    catalog_id: Option<String>,
    name: Option<String>,
    tool_mode: Option<String>,
}

async fn answering_model(asked: &Asked<'_>, chosen: Option<&str>) -> Result<AnsweringModel, ApiError> {
    let resolution = asked
        .state
        .storage
        .resolve_text_provider_for(asked.workspace_id, chosen, Some(role_name(&asked.role)))
        .await
        .map_err(map_storage_error)?;
    let notice = resolution
        .resolved
        .as_ref()
        .and_then(|resolved| resolved.notice.clone())
        .or(resolution.notice);
    let provider = resolution.resolved.map(|resolved| resolved.provider);
    let traits = provider
        .as_ref()
        .map(|provider| repomemo_ai::ModelTraits::from_metadata(&provider.metadata));
    Ok(AnsweringModel {
        notice,
        context_tokens: traits.as_ref().map(|traits| traits.context_tokens),
        tool_mode: traits.map(|traits| traits.tool_mode.as_str().to_owned()),
        catalog_id: provider
            .as_ref()
            .and_then(|provider| provider.metadata.get("cairn_model_id")?.as_str().map(str::to_owned)),
        name: provider
            .as_ref()
            .and_then(|provider| provider.model.clone().filter(|model| !model.trim().is_empty())),
        provider,
    })
}

/// What the workspace and its organization decided for every run in it.
struct WorkspaceRules {
    /// Tools the loop is not given, and jobs that are refused (V0.9.91).
    tools_off: Vec<(String, &'static str)>,
    /// Off, CAIRN is not given the tool that proposes personal memory, and reads none (V0.9.111).
    personal_memory: bool,
    /// The organization's instructions and their version (V0.9.109).
    instructions: Option<(String, i64)>,
    /// The organization's knowledge workspace, only for a person who can read it (V0.9.110).
    knowledge_workspace: Option<String>,
}

async fn workspace_rules(asked: &Asked<'_>) -> Result<WorkspaceRules, ApiError> {
    let (state, subject, workspace_id) = (asked.state, asked.subject, asked.workspace_id);
    let tools_off = state
        .storage
        .tools_off_for_workspace(workspace_id)
        .await
        .map_err(map_storage_error)?;
    let personal_memory = state
        .storage
        .personal_memory_policy_for_workspace(workspace_id)
        .await
        .map_err(map_storage_error)?
        .enabled;
    let instructions = state
        .storage
        .organization_instructions_for_workspace(workspace_id)
        .await
        .map_err(map_storage_error)?;
    let knowledge_workspace = match state
        .storage
        .knowledge_workspace_for(workspace_id)
        .await
        .map_err(map_storage_error)?
    {
        Some(knowledge) if subject.token_reaches(&knowledge) => {
            crate::effective_workspace_role(state, &subject.user_id, subject.is_system_admin, &knowledge)
                .await?
                .map(|_| knowledge)
        }
        _ => None,
    };
    Ok(WorkspaceRules {
        tools_off,
        personal_memory,
        instructions,
        knowledge_workspace,
    })
}

/// What a run of the loop is given, when the model works in Agent mode (V0.9.40) and the person did not choose Jobs (V0.9.114). The
/// loop spends one AI request for each model call, so the quota is not spent up front.
async fn loop_setup(
    asked: &Asked<'_>,
    provider: Option<&ProviderSettings>,
    rules: &WorkspaceRules,
    preferences: &CairnPreferences,
) -> Option<AgentLoopSetup> {
    let provider = provider.filter(|provider| crate::ai::cairn_mode_of(provider) == "agent")?;
    if preferences.mode.as_deref() == Some("jobs") {
        return None;
    }
    // The model's fallback, when it has one and may be used (V0.9.80).
    let fallbacks = crate::cairn_models::fallback_settings(asked.state, provider).await;
    let traits = repomemo_ai::ModelTraits::from_metadata(&provider.metadata);
    let runtime = asked.state.settings();
    let (quota_state, quota_subject) = (asked.state.clone(), asked.subject.clone());
    Some(AgentLoopSetup {
        tool_mode: traits.tool_mode,
        context_tokens: traits.context_tokens,
        max_steps: runtime.cairn_max_steps.clamp(1, 30) as usize,
        max_seconds: runtime.cairn_max_run_seconds.clamp(10, 600) as u64,
        max_run_tokens: runtime.cairn_max_run_tokens.max(0) as u64,
        disabled_tools: rules
            .tools_off
            .iter()
            .map(|(name, _)| name.clone())
            .chain((!rules.personal_memory).then(|| "propose_personal_memory".to_owned()))
            .collect(),
        ability: None,
        style: preferences.style_note(),
        effort: preferences.effort(),
        organization_instructions: rules.instructions.clone(),
        knowledge_workspace: rules.knowledge_workspace.clone(),
        fallbacks,
        can_write: !matches!(asked.role, WorkspaceRole::Viewer) && !asked.live.read_only,
        user_id: asked.subject.user_id.clone(),
        background_max_files: runtime.cairn_background_max_files.clamp(8, 1000) as usize,
        progress: asked.live.progress.clone(),
        cancel: asked.live.cancel.clone(),
        consume_quota: std::sync::Arc::new(move || {
            ai_access::consume_ai_quota(&quota_state, &quota_subject).map_err(|error| error.message)
        }),
    })
}

/// What became of a message that starts with an ability's /command: refused, or run under this name and version.
#[derive(Default)]
struct AbilityStart {
    refusal: Option<AgentReply>,
    ran: Option<(String, i64)>,
}

/// An ability run with its /command (V0.9.107): it needs Agent mode, asks for its fields first, and follows its instructions with
/// only its tools, of the tools the run has.
async fn start_ability(asked: &Asked<'_>, setup: &mut Option<AgentLoopSetup>) -> Result<AbilityStart, ApiError> {
    let mut start = AbilityStart::default();
    let Some((command, rest)) = split_command(&asked.message.message) else {
        return Ok(start);
    };
    let abilities = asked
        .state
        .storage
        .abilities_for_workspace(asked.workspace_id)
        .await
        .map_err(map_storage_error)?;
    let Some(ability) = abilities.into_iter().find(|ability| ability.command == command) else {
        return Ok(start);
    };
    let Some(setup) = setup.as_mut() else {
        start.refusal = Some(repomemo_api::lookup_reply(format!(
            "{} ({}) needs Agent mode. It is not on for you here: this workspace's model may not run in it, or you chose Jobs in your preferences.",
            ability.name, ability.command
        )));
        return Ok(start);
    };
    let missing = missing_inputs(rest, &ability.inputs);
    if !missing.is_empty() {
        let lines: Vec<String> = missing.iter().map(|label| format!("{label}: ")).collect();
        start.refusal = Some(repomemo_api::lookup_reply(format!(
            "{} needs a little more first. Send {} again with:\n\n{}",
            ability.name,
            ability.command,
            lines.join("\n")
        )));
        return Ok(start);
    }
    start.ran = Some((ability.name.clone(), ability.version));
    setup.ability = Some(repomemo_api::AgentAbility {
        name: ability.name,
        command: ability.command,
        version: ability.version,
        instructions: ability.instructions,
        tools: ability.tools,
        output_template: ability.output_template,
    });
    Ok(start)
}

/// The connection the run asks, once the person's role, the budgets and the quota allow it; or none, with why AI is kept from them.
async fn allowed_provider(
    asked: &Asked<'_>,
    provider: Option<ProviderSettings>,
    existing: Option<&AgentConversation>,
    in_loop: bool,
) -> Result<(Option<String>, Option<String>), ApiError> {
    let Some(provider) = provider else {
        return Ok((None, None));
    };
    let min_role = ai_access::workspace_ai_min_role(asked.state, asked.workspace_id).await?;
    if !min_role.allows(&asked.role) {
        return Ok((None, Some(ai_access::ai_not_allowed_message(min_role))));
    }
    // Lookups and searches never call the provider; anything else
    // may, if only to understand the message.
    let may_call_ai = match asked.message.capability {
        None => !in_loop,
        Some(capability) => agent_capabilities(true)
            .iter()
            .any(|info| info.id == capability && info.requires_ai),
    };
    if (may_call_ai || in_loop) && !asked.live.read_only {
        check_person_budget(asked, existing).await?;
        check_organization_budget(asked, &provider).await?;
    }
    if may_call_ai {
        ai_access::consume_ai_quota(asked.state, asked.subject)?;
    }
    // Asked with the person's own key where the operator allows one and they have one (V0.13.66).
    let own = match asked.state.settings().personal_ai_keys {
        true => asked
            .state
            .storage
            .provider_id_with_own_key(&provider, &asked.subject.user_id)
            .await
            .map_err(map_storage_error)?,
        false => None,
    };
    Ok((Some(own.unwrap_or(provider.id)), None))
}

fn budget_refusal(code: &'static str, message: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::TOO_MANY_REQUESTS, code, message)
}

/// The person's daily budgets of runs and tokens (V0.9.96), and the limit of the chat: past either, a run that would call the model is
/// refused. A new chat starts from nothing (V0.11.322).
async fn check_person_budget(asked: &Asked<'_>, existing: Option<&AgentConversation>) -> Result<(), ApiError> {
    let storage = &asked.state.storage;
    let budget = storage
        .person_budget(asked.workspace_id, &asked.subject.user_id, asked.by_administrator())
        .await
        .map_err(map_storage_error)?;
    if let Some(conversation) = existing {
        let limit = storage
            .chat_token_limit(asked.workspace_id, asked.by_administrator())
            .await
            .map_err(map_storage_error)?;
        if let Some(limit) = limit {
            let used = storage
                .chat_tokens_used(&conversation.id)
                .await
                .map_err(map_storage_error)?;
            if used >= limit {
                return Err(budget_refusal(
                    "chat_limit_used",
                    format!("This chat has used its {limit} tokens. Start a new chat to go on."),
                ));
            }
        }
    }
    if !budget.allows_a_run() {
        return Err(budget_refusal("budget_used", budget.refusal()));
    }
    Ok(())
}

/// The organization's monthly token budget (V0.9.97): administrators are told at 80 and 100 percent, once; at the cap CAIRN stops, or
/// keeps to models on the network.
async fn check_organization_budget(asked: &Asked<'_>, provider: &ProviderSettings) -> Result<(), ApiError> {
    let storage = &asked.state.storage;
    let Some(budget) = storage
        .organization_budget(asked.workspace_id)
        .await
        .map_err(map_storage_error)?
    else {
        return Ok(());
    };
    for threshold in [80, 100] {
        if budget.percent() >= threshold
            && storage
                .claim_budget_notice(&budget.organization_id, &budget.month, threshold)
                .await
                .map_err(map_storage_error)?
        {
            notify_budget(asked.state, &budget, threshold).await;
        }
    }
    if budget.used < budget.limit {
        return Ok(());
    }
    let local_only = budget.at_budget == "local_only";
    let cloud = repomemo_ai::is_cloud_connection(&provider.provider_type, provider.base_url.as_deref());
    if local_only && !cloud {
        return Ok(());
    }
    Err(budget_refusal(
        "organization_budget_used",
        if local_only {
            "Your organization used its monthly CAIRN budget: only models on its own network answer until next month."
        } else {
            "Your organization used its monthly CAIRN budget: CAIRN answers again next month."
        },
    ))
}

/// The message with what goes with it: the chat's older turns, what CAIRN remembers about this person and what they corrected.
async fn agent_request(
    asked: &Asked<'_>,
    existing: Option<&AgentConversation>,
    turns: &[AgentTurn],
    provider_id: Option<String>,
    context_tokens: Option<u32>,
) -> AgentRequest {
    let (storage, user_id, workspace_id) = (&asked.state.storage, &asked.subject.user_id, asked.workspace_id);
    // What the person told CAIRN was wrong earlier, and whether they stopped being offered to save decisions here (V0.9.53).
    let corrections = storage
        .open_agent_corrections(workspace_id, user_id, 5)
        .await
        .unwrap_or_default();
    let decision_offers_off = match existing {
        Some(conversation) => storage.decision_offers_off(&conversation.id).await.unwrap_or(false),
        None => false,
    };
    // What CAIRN remembers about this person goes into their own run and nobody else's (V0.9.51).
    let personal_memory = storage
        .personal_memory_for_run(user_id, workspace_id)
        .await
        .unwrap_or_default();
    // As many of the older turns as the model's window has room for, and a summary of the rest.
    let (history, summary, history_tokens) = conversation_memory(
        asked.state,
        asked.subject,
        workspace_id,
        existing.map(|conversation| conversation.id.as_str()),
        turns,
        history_of(turns),
        provider_id.as_deref(),
        context_tokens,
        role_name(&asked.role),
    )
    .await;
    AgentRequest {
        workspace_id: workspace_id.to_owned(),
        message: asked.message.message.clone(),
        capability: asked.message.capability,
        artifact_id: asked.message.artifact_id.clone(),
        artifact_ids: asked.message.artifact_ids.clone(),
        provider_id,
        ai_unavailable_reason: None,
        history,
        summary,
        personal_memory,
        corrections,
        decision_offers_off,
        history_tokens,
        exchanges: exchanges_of(turns),
    }
}

/// A reply made without running CAIRN.
fn without_a_run(reply: AgentReply) -> AgentOutcome {
    AgentOutcome {
        reply,
        correction: None,
        trace: None,
    }
}

/// What a reply and its trace have to say about how the answer was made.
struct RunFacts {
    had_personal_memory: bool,
    /// The version of the organization's instructions the run was given.
    instructions_version: Option<i64>,
    ability: Option<(String, i64)>,
    tools_off: Vec<(String, &'static str)>,
    model_notice: Option<String>,
    tools_tip: Option<&'static str>,
    model_name: Option<String>,
}

/// The reply with its notes, and without what this person or this workspace is not to be shown.
async fn fit_to_show(asked: &Asked<'_>, mut reply: AgentReply, facts: &RunFacts) -> Result<AgentReply, ApiError> {
    // A reply the model wrote with the person's own preferences in front of it may restate them, so it says so, and a chat
    // that is about to be shared can count such replies (V0.11.41).
    if facts.had_personal_memory && reply.generated {
        reply.warnings.push(PERSONAL_MEMORY_NOTE.to_owned());
    }
    // The answer says which ability, and which version, it followed.
    if let Some((name, version)) = &facts.ability {
        reply.reply_markdown = format!(
            "{}\n\n_Ability: {name}, version {version}_",
            reply.reply_markdown.trim_end()
        );
    }
    // Strict citations (V0.9.98): an answer about the workspace's content that cites nothing it read is not shown, and says what was read.
    if reply.generated
        && reply.citations.is_empty()
        && reply.proposals.is_empty()
        && asked
            .state
            .storage
            .strict_citations_for_workspace(asked.workspace_id)
            .await
            .map_err(map_storage_error)?
    {
        reply.reply_markdown = ungrounded(&reply);
        reply.generated = false;
    }
    // A job the router picked from the words that was turned off: what it made is dropped, and the person is told who turned it off.
    if let Some(refusal) = reply
        .capability
        .and_then(|capability| switched_off_reply(&facts.tools_off, capability))
    {
        reply = refusal;
    }
    reply.warnings.extend(facts.model_notice.clone());
    // An answer from passages that cites none of them usually could not find what was asked: say what would let CAIRN look.
    if let Some(tip) = facts.tools_tip {
        if reply.generated
            && reply.capability == Some(AgentCapability::AskQuestion)
            && !cites_a_source(&reply.reply_markdown)
        {
            reply.warnings.push(tip.to_owned());
        }
    }
    keep_allowed_proposals(&mut reply, asked);
    if reply.generated && reply.model.is_none() {
        reply.model.clone_from(&facts.model_name);
    }
    Ok(reply)
}

/// What is shown instead of an answer that cites nothing.
fn ungrounded(reply: &AgentReply) -> String {
    let read: Vec<String> = reply
        .files
        .iter()
        .map(|file| file.title.clone())
        .chain(reply.matches.iter().map(|hit| hit.title.clone()))
        .take(8)
        .collect();
    format!(
        "I could not ground this answer in what I read, so I am not showing it.{}",
        if read.is_empty() {
            " I read no file.".to_owned()
        } else {
            format!(" What I read: {}.", read.join(", "))
        }
    )
}

/// A routine proposes nothing: nobody is there to confirm it (V0.9.63). A viewer is not offered what would change the workspace
/// (V0.9.10); being remembered is not such a change, so they are still offered that (V0.9.51).
fn keep_allowed_proposals(reply: &mut AgentReply, asked: &Asked<'_>) {
    if asked.live.read_only {
        reply.proposals.clear();
        reply.changeset = None;
    }
    if !matches!(asked.role, WorkspaceRole::Viewer) || reply.proposals.is_empty() {
        return;
    }
    let before = reply.proposals.len();
    reply
        .proposals
        .retain(|proposal| proposal.kind == repomemo_domain::AgentProposalKind::SavePersonalMemory);
    if reply.proposals.len() < before {
        reply
            .warnings
            .push("Your role in this workspace cannot change it, so I cannot offer to do that.".to_owned());
    }
    if reply.proposals.is_empty() {
        reply.changeset = None;
    }
}

/// Keeps the message and its reply, and answers with the chat's id and the turn. The conversation is only created once there is a
/// reply to keep, so a rejected first message leaves no empty chat behind.
async fn store_exchange(
    asked: &Asked<'_>,
    existing: Option<AgentConversation>,
    requested_model: Option<&str>,
    all_workspaces: bool,
    reply: &AgentReply,
    correction: Option<String>,
) -> Result<(String, AgentTurn), ApiError> {
    let (storage, user_id, workspace_id) = (&asked.state.storage, &asked.subject.user_id, asked.workspace_id);
    let label = agent_turn_label(&asked.message);
    let conversation_id = match existing {
        Some(conversation) => conversation.id,
        None => {
            let created = storage
                .create_agent_conversation(workspace_id, user_id, &agent_conversation_title(&label))
                .await
                .map_err(map_storage_error)?;
            if all_workspaces {
                storage
                    .set_agent_conversation_all_workspaces(&created.id)
                    .await
                    .map_err(map_storage_error)?;
            }
            created.id
        }
    };
    // The chat keeps the model the person picked, so it answers with it from one message to the next.
    if let Some(model_id) = requested_model {
        storage
            .set_agent_conversation_model(&conversation_id, Some(model_id))
            .await
            .map_err(map_storage_error)?;
    }
    let turn = storage
        .append_agent_turn(&conversation_id, &label, &asked.message, reply)
        .await
        .map_err(map_storage_error)?;
    // What the person said was wrong is kept against the turn that holds the run's answer (V0.9.53).
    if let Some(statement) = correction {
        if let Err(error) = storage
            .add_agent_correction(
                workspace_id,
                user_id,
                Some(&conversation_id),
                Some(&turn.id),
                &statement,
            )
            .await
        {
            tracing::warn!(error = %format!("{error:#}"), "A correction could not be stored");
        }
    }
    Ok((conversation_id, turn))
}

/// How the message was answered, for the person who asked (V0.9.39): the loop's own trace, or one made from the reply. What steered
/// the run comes first: the organization's instructions, then the ability.
fn finished_trace(
    message: &AgentMessage,
    reply: &AgentReply,
    loop_trace: Option<RunTrace>,
    elapsed_ms: i64,
    facts: &RunFacts,
) -> RunTrace {
    let ran_loop = loop_trace.is_some();
    let mut trace = loop_trace.unwrap_or_else(|| agent_run_trace(message, reply, elapsed_ms));
    // A job the AI wrote has no provider count: it is charged by the length of what went in and what came out, so Jobs mode
    // is no longer free of the budgets (V0.11.235).
    if !ran_loop && reply.generated && trace.input_tokens == 0 && trace.output_tokens == 0 {
        trace.input_tokens = estimated_tokens(message.message.chars().count());
        trace.output_tokens = estimated_tokens(reply.reply_markdown.chars().count());
    }
    let instructions = facts
        .instructions_version
        .filter(|_| ran_loop)
        .map(|version| format!("Organization instructions: version {version}"));
    let ability = facts
        .ability
        .as_ref()
        .map(|(name, version)| format!("Ability: {name}, version {version}"));
    let notes = instructions
        .into_iter()
        .chain(ability)
        .map(|summary| repomemo_domain::AgentStep {
            position: 0,
            kind: "note".to_owned(),
            tool: None,
            summary,
            evidence: Vec::new(),
            duration_ms: 0,
            error: None,
        });
    trace.steps.splice(0..0, notes);
    for (index, step) in trace.steps.iter_mut().enumerate() {
        step.position = index as i64 + 1;
    }
    trace
}

/// The model a run was given, as the run records it.
struct UsedModel {
    provider_id: Option<String>,
    name: Option<String>,
    tool_mode: Option<String>,
    /// Its id in the catalog of models, which has its price.
    catalog_id: Option<String>,
}

/// Records the run. A trace that cannot be stored never fails the answer.
async fn record_run(
    asked: &Asked<'_>,
    conversation_id: &str,
    turn_id: &str,
    used: UsedModel,
    mut trace: RunTrace,
    (started_at, ended_at): (DateTime<Utc>, DateTime<Utc>),
) {
    let sent = std::mem::take(&mut trace.sent);
    let cost_micros = crate::cairn_models::cost_of(asked.state, used.catalog_id.as_deref(), &trace).await;
    let recorded = asked
        .state
        .storage
        .record_agent_run(repomemo_storage::NewAgentRun {
            turn_id: Some(turn_id.to_owned()),
            conversation_id: conversation_id.to_owned(),
            user_id: asked.subject.user_id.clone(),
            workspace_id: asked.workspace_id.to_owned(),
            origin: "chat".to_owned(),
            provider_id: used.provider_id,
            model: used.name,
            tool_mode: used.tool_mode,
            state: trace.state,
            input_tokens: trace.input_tokens,
            output_tokens: trace.output_tokens,
            cost_micros,
            started_at: started_at.to_rfc3339(),
            ended_at: Some(ended_at.to_rfc3339()),
            steps: trace.steps,
        })
        .await;
    let kept = match recorded {
        Ok(run_id) if !sent.is_empty() => {
            let messages = serde_json::to_string(&sent).unwrap_or_default();
            asked.state.storage.keep_run_sent(&run_id, &messages).await
        }
        other => other.map(|_| ()),
    };
    if let Err(error) = kept {
        tracing::warn!(error = %format!("{error:#}"), "A CAIRN run trace could not be stored");
    }
}

/// The line of the workspace's activity feed for an answer the AI wrote.
async fn record_answered(asked: &Asked<'_>) {
    let question: String = asked.message.message.trim().chars().take(240).collect();
    record_workspace_activity(
        asked.state,
        asked.workspace_id,
        &asked.subject.user_id,
        "assistant_answered",
        "workspace",
        Some(asked.workspace_id),
        format!("Asked the assistant: {question}"),
    )
    .await;
}
