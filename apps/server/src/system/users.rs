//! Accounts as an administrator sees them: roles, sessions, deactivating, offboarding and anonymizing.

use super::*;
use crate::ListPage;

pub(crate) async fn list_users(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<SystemUser>>), ApiError> {
    require_system_admin(&subject)?;
    let listed = state.storage.list_system_users().await.map_err(map_storage_error)?;
    page.of(listed, |user| &user.id)
}

#[derive(Debug, Deserialize)]
pub(crate) struct SystemAdminRequest {
    pub(crate) enabled: bool,
}

pub(crate) async fn set_system_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_system_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "system_admin_granted",
            format!("Made {who} a system administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "system_admin_revoked",
            format!("Removed {who} from the system administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn set_app_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_app_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "app_admin_granted",
            format!("Made {who} an app administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "app_admin_revoked",
            format!("Removed {who} from the app administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Makes a person a CAIRN administrator, or removes the role. System administrators are CAIRN administrators by right and
/// keep that whatever this flag says.
pub(crate) async fn set_cairn_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_cairn_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "cairn_admin_granted",
            format!("Made {who} a CAIRN administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "cairn_admin_revoked",
            format!("Removed {who} from the CAIRN administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Signs a user out of every device.
pub(crate) async fn end_user_sessions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .end_user_sessions(&user_id)
        .await
        .map_err(map_storage_error)?;
    // The administrator's way to cut an account off: its scripts too.
    let tokens = state
        .storage
        .revoke_user_personal_tokens(&user_id)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    let detail = if tokens > 0 {
        format!("Signed {who} out of every device and revoked {tokens} personal access token(s).")
    } else {
        format!("Signed {who} out of every device.")
    };
    audit(&state, &subject, "user_sessions_ended", detail).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Lifts a sign-in lockout of a user's account, from every address.
pub(crate) async fn unlock_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    let email = user.email.clone().unwrap_or_default().to_lowercase();
    let cleared = state.guards.logins.clear_account(&email);
    audit(
        &state,
        &subject,
        "user_unlocked",
        format!("Lifted sign-in lockouts of {email}."),
    )
    .await;
    Ok(Json(json!({ "cleared": cleared })))
}

/// Lists the organizations and workspaces that must change hands before an
/// account can be deactivated, as a sentence.
pub(crate) fn owned_places_text(places: &[repomemo_storage::OwnedPlace]) -> String {
    let shown: Vec<String> = places
        .iter()
        .take(5)
        .map(|place| format!("{} “{}”", place.kind, place.name))
        .collect();
    let more = places.len().saturating_sub(shown.len());
    if more > 0 {
        format!("{} and {more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

/// Deactivates an account: it cannot sign in or use a token, its sessions,
/// tokens and the invitations it sent end, and what it wrote stays. Owners
/// transfer what they own first, and the last system administrator and the
/// caller's own account are refused.
pub(crate) async fn deactivate_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if user.id == subject.user_id {
        return Err(ApiError::conflict(
            "You cannot deactivate your own account. Ask another system administrator.",
        ));
    }
    let owned = state.storage.owned_places(&user_id).await.map_err(map_storage_error)?;
    if !owned.is_empty() {
        return Err(ApiError::conflict(format!(
            "This account owns {}. Transfer the ownership first, then deactivate it.",
            owned_places_text(&owned)
        )));
    }
    let who = user.email.unwrap_or(user.display_name);
    let Some(ended) = state
        .storage
        .deactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    else {
        return Err(ApiError::conflict(format!("{who} is already deactivated.")));
    };
    audit(
        &state,
        &subject,
        "user_deactivated",
        format!(
            "Deactivated {who}: ended their sessions, revoked {} personal access token(s) and withdrew {} invitation(s) they sent.",
            ended.personal_tokens, ended.invitations
        ),
    )
    .await;
    Ok(Json(json!({
        "personal_tokens_revoked": ended.personal_tokens,
        "invitations_withdrawn": ended.invitations,
    })))
}

/// What offboarding an account involves, before anything is done: what it owns, its open tasks and reviews, and what
/// deactivating ends.
pub(crate) async fn offboarding_preview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    let mut preview = state
        .storage
        .offboarding_preview(&user_id)
        .await
        .map_err(map_storage_error)?;
    preview["last_system_administrator"] = json!(
        state
            .storage
            .user_access(&user_id)
            .await
            .map_err(ApiError::internal)?
            .is_some_and(|a| a.is_system_admin)
            && state
                .storage
                .other_active_system_admins(&user_id)
                .await
                .map_err(ApiError::internal)?
                == 0
    );
    Ok(Json(preview))
}

#[derive(Debug, Deserialize)]
pub(crate) struct OffboardRequest {
    /// Who receives what the account owns and its open tasks and reviews. Required when there is any.
    #[serde(default)]
    pub(crate) transfer_to: Option<String>,
}

/// Offboards an account in one guarded step: everything it owns and every open task and review goes to the person
/// chosen, then the account is deactivated and the result is checked. Everything that can refuse is checked before
/// anything changes: the last system administrator, the caller's own account, and a recipient who cannot take over.
pub(crate) async fn offboard_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<OffboardRequest>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if user.id == subject.user_id {
        return Err(ApiError::conflict(
            "You cannot offboard your own account. Ask another system administrator.",
        ));
    }
    if state
        .storage
        .is_deactivated(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("This account is already deactivated."));
    }
    let admin = state
        .storage
        .user_access(&user_id)
        .await
        .map_err(ApiError::internal)?
        .is_some_and(|a| a.is_system_admin);
    if admin
        && state
            .storage
            .other_active_system_admins(&user_id)
            .await
            .map_err(ApiError::internal)?
            == 0
    {
        return Err(ApiError::conflict(
            "This is the last system administrator. Grant the role to someone else first.",
        ));
    }
    let preview = state
        .storage
        .offboarding_preview(&user_id)
        .await
        .map_err(map_storage_error)?;
    let owned = state.storage.owned_places(&user_id).await.map_err(map_storage_error)?;
    let has_work = !owned.is_empty() || preview["open_tasks"].as_i64().unwrap_or(0) > 0;
    let recipient = match request.transfer_to.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => Some(id.to_owned()),
        None if has_work => {
            return Err(ApiError::bad_request(
                "Choose who receives what this account owns and its open tasks and reviews.",
            ))
        }
        None => None,
    };
    if let Some(recipient) = &recipient {
        if *recipient == user_id {
            return Err(ApiError::bad_request("Choose someone else to receive the work."));
        }
        if state
            .storage
            .user_access(recipient)
            .await
            .map_err(ApiError::internal)?
            .is_none()
        {
            return Err(ApiError::bad_request("The person chosen is not an active account."));
        }
        // Everything that could refuse is asked before anything is changed.
        for place in &owned {
            let can_take = if place.kind == "organization" {
                state.storage.user_belongs_to_organization(recipient, &place.id).await
            } else {
                can_take_workspace(&state, recipient, &place.id).await
            }
            .map_err(map_storage_error)?;
            if !can_take {
                return Err(ApiError::conflict(format!(
                    "The person chosen is not a member of {} “{}”. Choose someone who is.",
                    place.kind, place.name
                )));
            }
        }
        let blockers = state
            .storage
            .task_handover_blockers(&user_id, recipient)
            .await
            .map_err(map_storage_error)?;
        if !blockers.is_empty() {
            return Err(ApiError::conflict(format!(
                "The person chosen cannot open {}, where open tasks wait. Choose someone who can, or add them first.",
                blockers.join(", ")
            )));
        }
    }
    let who = user.email.clone().unwrap_or(user.display_name.clone());
    let mut transferred = 0;
    if let Some(recipient) = &recipient {
        for place in &owned {
            if place.kind == "organization" {
                state
                    .storage
                    .transfer_organization_ownership(&place.id, recipient)
                    .await
                    .map_err(map_storage_error)?;
            } else {
                state
                    .storage
                    .transfer_workspace_ownership(&place.id, recipient)
                    .await
                    .map_err(map_storage_error)?;
            }
            transferred += 1;
        }
    }
    let tasks_moved = match &recipient {
        Some(recipient) => state
            .storage
            .reassign_open_tasks(&user_id, recipient)
            .await
            .map_err(map_storage_error)?,
        None => 0,
    };
    let Some(ended) = state
        .storage
        .deactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    else {
        return Err(ApiError::conflict(format!("{who} is already deactivated.")));
    };
    let remaining = state
        .storage
        .offboarding_remaining(&user_id, &chrono::Utc::now().to_rfc3339())
        .await
        .map_err(map_storage_error)?;
    let verified = ["sessions", "personal_tokens", "invitations", "open_tasks"]
        .iter()
        .all(|key| remaining[*key].as_i64() == Some(0));
    audit(
        &state,
        &subject,
        "user_offboarded",
        format!(
            "Offboarded {who}: handed over {transferred} owned place(s) and {tasks_moved} open task(s) or review(s), ended their sessions, revoked {} token(s) and withdrew {} invitation(s). Revocation {}.",
            ended.personal_tokens,
            ended.invitations,
            if verified { "verified" } else { "NOT verified" }
        ),
    )
    .await;
    Ok(Json(json!({
        "ownership_transferred": transferred,
        "tasks_reassigned": tasks_moved,
        "personal_tokens_revoked": ended.personal_tokens,
        "invitations_withdrawn": ended.invitations,
        "verified": verified,
        "remaining": remaining,
    })))
}

pub(crate) async fn can_take_workspace(state: &AppState, recipient: &str, workspace_id: &str) -> anyhow::Result<bool> {
    Ok(state
        .storage
        .workspace_role_for_user(recipient, workspace_id)
        .await?
        .is_some()
        || state
            .storage
            .user_in_workspace_organization(recipient, workspace_id)
            .await?)
}

#[derive(Debug, Deserialize)]
pub(crate) struct AnonymizeRequest {
    /// The account's email address, typed to confirm: this cannot be undone.
    pub(crate) confirm: String,
}

/// Removes the personal data of a deactivated account for good: its address,
/// name, password, picture, memberships, notices and conversations. What it
/// wrote stays, credited to "Former member". It cannot be undone.
pub(crate) async fn anonymize_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<AnonymizeRequest>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if state
        .storage
        .is_anonymized(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("This account is already anonymized."));
    }
    if !state
        .storage
        .is_deactivated(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("Deactivate the account before anonymizing it."));
    }
    let email = user.email.clone().unwrap_or_default();
    if request.confirm.trim().to_lowercase() != email.to_lowercase() {
        return Err(ApiError::bad_request(
            "Type the account's email address to confirm: anonymizing cannot be undone.",
        ));
    }
    let removed = state
        .storage
        .anonymize_user(&user_id)
        .await
        .map_err(map_storage_error)?;
    // The record names the account by its id: its address is gone.
    audit(
        &state,
        &subject,
        "user_anonymized",
        format!(
            "Anonymized the account {user_id}: removed {} membership(s), {} notice(s) and {} conversation(s), and rewrote {} summary line(s).",
            removed.memberships, removed.notifications, removed.conversations, removed.summaries_rewritten
        ),
    )
    .await;
    Ok(Json(json!({
        "memberships_removed": removed.memberships,
        "notices_removed": removed.notifications,
        "conversations_removed": removed.conversations,
        "summaries_rewritten": removed.summaries_rewritten,
    })))
}

/// Lets a deactivated account sign in again, with the password it had.
pub(crate) async fn reactivate_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if state
        .storage
        .is_anonymized(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict(
            "An anonymized account cannot be reactivated: its password and address are gone.",
        ));
    }
    let who = user.email.unwrap_or(user.display_name);
    if !state
        .storage
        .reactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    {
        return Err(ApiError::conflict(format!("{who} is not deactivated.")));
    }
    audit(
        &state,
        &subject,
        "user_reactivated",
        format!("Reactivated {who}. They sign in again with their password."),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
