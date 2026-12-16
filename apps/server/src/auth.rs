use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::*;

/// Registration is open by configuration, or because nobody has an account
/// yet (so a server with registration closed can still get its first owner).
pub(crate) async fn registration_open(state: &AppState) -> Result<bool, ApiError> {
    // Nobody registers before the onboarding is done.
    if setup::setup_pending(state).await? {
        return Ok(false);
    }
    if state.settings().allow_registration {
        return Ok(true);
    }
    Ok(state.storage.count_users().await.map_err(ApiError::internal)? == 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthAction {
    /// Signing in or registering: guessable, so tightly limited.
    SignIn,
    /// Refreshing a session: every open tab does it and the token cannot be
    /// guessed, so it only needs protecting from floods.
    Refresh,
}

/// Counts one authentication request against the client address's quota.
pub(crate) fn check_auth_quota(state: &AppState, client: &ClientIp, action: AuthAction) -> Result<(), ApiError> {
    let quota = match action {
        AuthAction::SignIn => state.settings().auth_quota,
        AuthAction::Refresh => Quota {
            limit: state.settings().auth_quota.limit.saturating_mul(4),
            ..state.settings().auth_quota
        },
    };
    state
        .guards
        .auth
        .check(&format!("{action:?}:{}", client.limit_key()), quota)
        .map_err(|wait| {
            tracing::warn!(target: "audit", client = %client.0, ?action, "Authentication rate limit reached");
            too_many_requests(
                format!(
                    "Too many sign-in attempts from this address. Try again in {}.",
                    wait_text(wait)
                ),
                wait,
            )
        })
}

/// Registration attempts for an address that already has an account, which
/// each mail its owner, per address per hour.
const KNOWN_ADDRESS_NOTICES_PER_HOUR: u32 = 2;

#[derive(Debug, Serialize)]
pub(crate) struct RegistrationNotice {
    message: &'static str,
}

/// An open registration without an invitation answers the same for an address
/// that is new and for one that has an account, when mail can carry the
/// difference: a new address gets its account (to sign in to, with the
/// password just chosen) and a confirmation link; a known one gets a message
/// to its owner and nothing changes. Without mail, or without the public
/// address, it keeps answering `201` with a session, and `409` for a known
/// address.
async fn registers_without_revealing(state: &AppState) -> bool {
    state.mail.is_ready().await
        && state.mail.link("/login").is_some()
        && state.storage.count_users().await.is_ok_and(|users| users > 0)
}

async fn register_without_revealing(
    state: &AppState,
    client: &ClientIp,
    request: RegisterRequest,
) -> Result<Response, ApiError> {
    validate_registration(&request)?;
    let address = request.email.trim().to_lowercase();
    if !repomemo_mail::valid_address(&address) {
        return Err(ApiError::bad_request("That is not a valid email address."));
    }
    // The password is hashed whatever the address, so the time taken does
    // not tell the two cases apart.
    let password_hash = hash_password(&request.password).await?;
    let existing = state
        .storage
        .find_user_for_auth(&address)
        .await
        .map_err(ApiError::internal)?;
    match existing {
        Some(account) => {
            tracing::info!(target: "audit", user_id = %account.user.id, client = %client.0, "Registration attempted for an address that has an account");
            let within_limit = state
                .guards
                .auth
                .check(
                    &format!("registered:{address}"),
                    crate::Quota::per_hour(KNOWN_ADDRESS_NOTICES_PER_HOUR),
                )
                .is_ok();
            let deactivated = state.storage.is_deactivated(&account.user.id).await.unwrap_or(true);
            if within_limit && !deactivated {
                let link = state.mail.link("/login").unwrap_or_default();
                let body = format!(
                    "Someone tried to create a RepoMemo account with this email address, which already has one.\n\n\
                     Nothing changed. If it was you, sign in here, or choose \"Forgot your password?\" on that page:\n\n\
                     {link}\n\n\
                     If it was not you, you can ignore this message.\n"
                );
                let _ = state
                    .mail
                    .send_to(
                        &address,
                        "Someone tried to register with your address",
                        &body,
                        "registration_attempt",
                    )
                    .await;
            }
        }
        None => {
            let user = state
                .storage
                .create_user(&address, &request.display_name, &password_hash)
                .await
                .map_err(ApiError::internal)?;
            state
                .storage
                .touch_user_connection(&user.id)
                .await
                .map_err(ApiError::internal)?;
            tracing::info!(target: "audit", user_id = %user.id, client = %client.0, "Account registered");
            if let Err(error) = state.storage.mark_email_unverified(&user.id).await {
                tracing::error!(error = %error, "Failed to mark an address as unverified");
            }
            crate::verification::send_link(state, &user).await;
        }
    }
    Ok((
        StatusCode::ACCEPTED,
        Json(RegistrationNotice {
            message: "If this address can be used, the account is ready: sign in with the email and password you just chose. An address that already has an account gets a message instead, and nothing changes for it.",
        }),
    )
        .into_response())
}

pub(crate) async fn register(
    State(state): State<AppState>,
    client: ClientIp,
    Json(request): Json<RegisterRequest>,
) -> Result<Response, ApiError> {
    check_auth_quota(&state, &client, AuthAction::SignIn)?;
    // Whatever the settings or an invitation say: a personal install has one account.
    if state.personal {
        return Err(ApiError::forbidden_because(
            "This is a personal install: it has one account.",
        ));
    }
    if setup::setup_pending(&state).await? {
        return Err(ApiError::forbidden_because(
            "This server is not set up yet. Its administrator must finish the setup first.",
        ));
    }
    if let Some(name) = identity::enforced_provider(&state).await? {
        return Err(ApiError::forbidden_because(format!(
            "Accounts on this server are created through {name}. Open your invitation and continue with the provider."
        )));
    }
    match request
        .invitation_token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
    {
        Some(token) => access::invitation_allows_registration(&state, token, &request.email).await?,
        None => {
            if !registration_open(&state).await? {
                return Err(ApiError::forbidden_because(
                    "Registration is closed on this server. Ask an administrator for an account.",
                ));
            }
            if registers_without_revealing(&state).await {
                return register_without_revealing(&state, &client, request).await;
            }
        }
    }
    validate_registration(&request)?;
    if state
        .storage
        .find_user_for_auth(&request.email)
        .await
        .map_err(map_storage_error)?
        .is_some()
    {
        return Err(ApiError::conflict("An account already exists for this email address."));
    }
    let password_hash = hash_password(&request.password).await?;
    let user = state
        .storage
        .create_user(&request.email, &request.display_name, &password_hash)
        .await
        .map_err(ApiError::internal)?;
    state
        .storage
        .touch_user_connection(&user.id)
        .await
        .map_err(ApiError::internal)?;
    tracing::info!(target: "audit", user_id = %user.id, client = %client.0, "Account registered");
    // The first account of a new server administers it. Accounts listed in
    // REPOMEMO_SYSTEM_ADMIN_EMAILS are promoted only at startup, once they
    // exist: email addresses are not verified, so whoever registers a listed
    // address first must not get the role.
    let first_account = state.storage.count_users().await.map_err(ApiError::internal)? == 1
        && state.storage.system_admin_count().await.map_err(ApiError::internal)? == 0;
    if first_account {
        state
            .storage
            .set_system_admin(&user.id, true)
            .await
            .map_err(ApiError::internal)?;
        // With the onboarding off, the first account sets the server up.
        state
            .storage
            .complete_setup(Some(&user.id))
            .await
            .map_err(ApiError::internal)?;
        let detail = format!(
            "{} became a system administrator as the first account on this server.",
            user.email.as_deref().unwrap_or("A new account")
        );
        tracing::info!(target: "audit", user_id = %user.id, "{detail}");
        if let Err(error) = state
            .storage
            .record_system_event(Some(&user.id), "system_admin_granted", &detail)
            .await
        {
            tracing::error!(error = %error, "Failed to record a system audit event");
        }
    } else if user.email.as_deref().is_some_and(|email| {
        state
            .settings()
            .system_admin_emails
            .iter()
            .any(|listed| listed == email)
    }) {
        tracing::warn!(target: "audit", user_id = %user.id, "An account registered with an address listed in REPOMEMO_SYSTEM_ADMIN_EMAILS. It was not made a system administrator; if it belongs to the intended person, grant the role in System › Users.");
    }
    // An invitation was sent to this address, and the first account administers
    // the server: both are known. Anyone else proves the address with a link.
    let invited = request
        .invitation_token
        .as_deref()
        .is_some_and(|token| !token.trim().is_empty());
    if !first_account && !invited {
        if let Err(error) = state.storage.mark_email_unverified(&user.id).await {
            tracing::error!(error = %error, "Failed to mark an address as unverified");
        }
        if crate::verification::enforced(&state).await {
            crate::verification::send_link(&state, &user).await;
        }
    }
    let response = issue_session(&state, user).await?;
    Ok((StatusCode::CREATED, Json(response)).into_response())
}

pub(crate) async fn login(
    State(state): State<AppState>,
    client: ClientIp,
    Json(request): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    check_auth_quota(&state, &client, AuthAction::SignIn)?;
    let email = request.email.trim().to_lowercase();
    // Failures are counted per account and address, and per account across
    // all addresses with a higher bar, so one attacker cannot lock a victim
    // out from everywhere while a distributed one is still slowed down.
    let pair_key = format!("login:{email}|{}", client.limit_key());
    let account_key = format!("login:{email}");
    let settings = state.settings();
    for key in [&pair_key, &account_key] {
        if let Some(wait) = state.guards.logins.locked_for(key) {
            // Anyone can lock an account by failing from many addresses, or
            // from one the owner shares; the owner's own device, which
            // still holds a session, gets through (review L10).
            if known_device(&state, &email, request.refresh_token.as_deref()).await {
                continue;
            }
            tracing::warn!(target: "audit", email = ?email, client = %client.0, "Sign-in refused: account temporarily locked");
            return Err(too_many_requests(
                format!(
                    "Too many failed sign-in attempts for this account. Try again in {}.",
                    wait_text(wait)
                ),
                wait,
            ));
        }
    }
    let account = state
        .storage
        .find_user_for_auth(&request.email)
        .await
        .map_err(|_| invalid_credentials())?;
    // Verify against a fixed hash when the account does not exist, so the
    // response time does not reveal which email addresses have accounts.
    let (stored_hash, user) = match account {
        Some(account) => (account.password_hash, Some(account.user)),
        None => (dummy_password_hash().to_owned(), None),
    };
    let verified = verify_password(&request.password, &stored_hash).await?;
    let Some(user) = user.filter(|_| verified) else {
        // `|`, not `||`: both counters must see every failure.
        let locked = state
            .guards
            .logins
            .record_failure(&pair_key, settings.login_max_failures, settings.login_lockout)
            | state.guards.logins.record_failure(
                &account_key,
                settings.login_max_failures.saturating_mul(5),
                settings.login_lockout,
            );
        tracing::warn!(target: "audit", email = ?email, client = %client.0, locked, "Sign-in failed");
        return Err(invalid_credentials());
    };
    // Said only after the password is right, so it does not tell anyone
    // else which addresses have accounts.
    if state
        .storage
        .is_deactivated(&user.id)
        .await
        .map_err(ApiError::internal)?
    {
        tracing::warn!(target: "audit", user_id = %user.id, client = %client.0, "Sign-in refused: account deactivated");
        return Err(ApiError::forbidden_because(
            "This account has been deactivated. Ask a system administrator to reactivate it.",
        ));
    }
    identity::password_sign_in_allowed(&state, &user.id).await?;
    // A correct password alone never opens a session of an account with two-step sign-in.
    if !mfa::check_second_factor(&state, &user.id, request.mfa_code.as_deref()).await? {
        // `|`, not `||`: both counters must see every failure.
        let locked = state
            .guards
            .logins
            .record_failure(&pair_key, settings.login_max_failures, settings.login_lockout)
            | state.guards.logins.record_failure(
                &account_key,
                settings.login_max_failures.saturating_mul(5),
                settings.login_lockout,
            );
        tracing::warn!(target: "audit", email = ?email, client = %client.0, locked, "Sign-in failed: wrong second factor");
        return Err(mfa::wrong_code());
    }
    state.guards.logins.clear(&pair_key);
    state
        .storage
        .touch_user_connection(&user.id)
        .await
        .map_err(ApiError::internal)?;
    if let Some(zone) = request
        .time_zone
        .as_deref()
        .filter(|zone| crate::profile::valid_time_zone(zone))
    {
        if let Err(error) = state.storage.set_user_time_zone(&user.id, zone, true).await {
            tracing::warn!(user_id = %user.id, %error, "The browser's time zone was not kept");
        }
    }
    tracing::info!(target: "audit", user_id = %user.id, client = %client.0, "Signed in");
    Ok(Json(issue_session(&state, user).await?))
}

/// Whether `refresh_token` is a usable session token of the account `email`.
pub(crate) async fn known_device(state: &AppState, email: &str, refresh_token: Option<&str>) -> bool {
    let Some(token) = refresh_token.filter(|token| !token.is_empty()) else {
        return false;
    };
    let (Ok(Some(owner)), Ok(Some(user))) = (
        state.storage.refresh_token_user(token).await,
        state.storage.find_user_by_email(email).await,
    ) else {
        return false;
    };
    owner == user.id
}

/// Exchanges a valid refresh token for a new access token and a rotated refresh token.
pub(crate) async fn refresh_session(
    State(state): State<AppState>,
    client: ClientIp,
    Json(request): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    check_auth_quota(&state, &client, AuthAction::Refresh)?;
    // A session that began with the provider can be renewed only until its absolute deadline.
    let identity_session = state
        .storage
        .identity_session(&request.refresh_token)
        .await
        .map_err(ApiError::internal)?;
    if let Some((_, _, reauth_by)) = &identity_session {
        if *reauth_by < Utc::now().to_rfc3339() {
            state
                .storage
                .revoke_refresh_token(&request.refresh_token)
                .await
                .map_err(ApiError::internal)?;
            return Err(ApiError::unauthorized());
        }
    }
    let user_id = match state
        .storage
        .consume_refresh_token(&request.refresh_token)
        .await
        .map_err(ApiError::internal)?
    {
        repomemo_storage::RefreshOutcome::Rotated(user_id) => user_id,
        repomemo_storage::RefreshOutcome::Refused => return Err(ApiError::unauthorized()),
        // Another tab of the same browser renewed the session a moment ago: nothing was revoked and the
        // cookie must not be cleared. The caller asks again with the cookie it holds now.
        repomemo_storage::RefreshOutcome::JustRotated => {
            return Err(ApiError::conflict(
                "This session was just renewed in another tab; try again.",
            ))
        }
    };
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    let session = issue_session(&state, user).await?;
    if let Some((issuer, sid, reauth_by)) = identity_session {
        state
            .storage
            .attach_identity_session(&session.refresh_token, &issuer, sid.as_deref(), &reauth_by)
            .await
            .map_err(ApiError::internal)?;
    }
    Ok(Json(session))
}

pub(crate) async fn logout(
    State(state): State<AppState>,
    Json(request): Json<RefreshRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .storage
        .revoke_refresh_token(&request.refresh_token)
        .await
        .map_err(ApiError::internal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ends every session of the caller on every device: access tokens stop
/// working at once and refresh tokens are revoked.
/// One signed-in session of an account.
#[derive(Debug, serde::Serialize)]
pub(crate) struct SessionView {
    id: i64,
    /// When the device last renewed its session.
    renewed_at: String,
    /// When it lapses if it is not used.
    expires_at: String,
    /// Whether it is the browser asking.
    current: bool,
}

/// The person's own sessions (V0.11.37). The browser's cookie, sent here, marks which one is asking.
pub(crate) async fn list_sessions(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<Vec<SessionView>>, ApiError> {
    let current = web_session::cookie_token(&headers);
    let sessions = state
        .storage
        .list_refresh_sessions(&subject.user_id, current.as_deref())
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(
        sessions
            .into_iter()
            .map(|(id, renewed_at, expires_at, current)| SessionView {
                id,
                renewed_at,
                expires_at,
                current,
            })
            .collect(),
    ))
}

/// Ends one of the person's own sessions; another account's is not found.
pub(crate) async fn end_session(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    axum::extract::Path(session_id): axum::extract::Path<i64>,
) -> Result<StatusCode, ApiError> {
    let ended = state
        .storage
        .end_refresh_session(&subject.user_id, session_id)
        .await
        .map_err(ApiError::internal)?;
    if !ended {
        return Err(ApiError::not_found("There is no such session."));
    }
    state
        .storage
        .record_system_event(
            Some(&subject.user_id),
            "session_ended",
            "A signed-in device was ended by its owner",
        )
        .await
        .map_err(ApiError::internal)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn logout_everywhere(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    body: Option<Json<crate::requests::LogoutEverywhereRequest>>,
) -> Result<StatusCode, ApiError> {
    state
        .storage
        .end_user_sessions(&subject.user_id)
        .await
        .map_err(ApiError::internal)?;
    let revoke_tokens = body.is_some_and(|Json(request)| request.revoke_tokens);
    let tokens = if revoke_tokens {
        state
            .storage
            .revoke_user_personal_tokens(&subject.user_id)
            .await
            .map_err(ApiError::internal)?
    } else {
        0
    };
    tracing::info!(target: "audit", user_id = %subject.user_id, tokens_revoked = tokens, "Signed out of every session");
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn session(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<SharedSession>, ApiError> {
    let user = state
        .storage
        .find_user(&subject.user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    let memberships = state
        .storage
        .workspace_memberships_for_user(&subject.user_id)
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(SharedSession {
        user,
        authentication: "jwt".to_owned(),
        memberships,
        is_system_admin: subject.is_system_admin,
        is_app_admin: subject.is_app_admin,
        is_cairn_admin: subject.is_system_admin || subject.is_cairn_admin,
        can_create_organizations: state.settings().organization_creators == "everyone"
            || subject.is_system_admin
            || subject.is_app_admin,
    }))
}

/// Changes the caller's password. Every existing session ends (other devices
/// are signed out at once) and a fresh session is returned for this one.
pub(crate) async fn change_profile_password(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    let account = state
        .storage
        .find_user(&subject.user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    validate_password(&request.new_password, account.email.as_deref())?;
    validate_password_names(&request.new_password, &account.display_name)?;
    let stored_account = state
        .storage
        .find_user_for_auth(account.email.as_deref().unwrap_or_default())
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    if !check_current_password(
        &state,
        &subject.user_id,
        &request.current_password,
        &stored_account.password_hash,
    )
    .await?
    {
        tracing::warn!(target: "audit", user_id = %subject.user_id, "Password change refused: wrong current password");
        return Err(ApiError::bad_request("Current password is incorrect."));
    }
    let password_hash = hash_password(&request.new_password).await?;
    state
        .storage
        .update_user_password(&subject.user_id, &password_hash)
        .await
        .map_err(map_storage_error)?;
    state
        .storage
        .end_user_sessions(&subject.user_id)
        .await
        .map_err(ApiError::internal)?;
    let tokens = if request.revoke_tokens {
        state
            .storage
            .revoke_user_personal_tokens(&subject.user_id)
            .await
            .map_err(ApiError::internal)?
    } else {
        0
    };
    tracing::info!(target: "audit", user_id = %subject.user_id, tokens_revoked = tokens, "Password changed; other sessions ended");
    Ok(Json(issue_session(&state, account).await?))
}

/// A display name: 1 to 120 bytes once trimmed, with no control character (a terminal escape in a name would be obeyed by an
/// administrator's console) and no text-direction mark (which reorders the text around it).
pub(crate) fn validate_display_name(display_name: &str) -> Result<(), ApiError> {
    let trimmed = display_name.trim();
    if trimmed.is_empty() || trimmed.len() > 120 {
        return Err(ApiError::bad_request(
            "Display name must be between 1 and 120 characters.",
        ));
    }
    if trimmed.chars().any(|character| {
        character.is_control()
            || matches!(
                character,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
    }) {
        return Err(ApiError::bad_request(
            "Display name must not contain control or text-direction characters.",
        ));
    }
    Ok(())
}

pub(crate) fn validate_registration(request: &RegisterRequest) -> Result<(), ApiError> {
    validate_display_name(&request.display_name)?;
    validate_password(&request.password, Some(&request.email))?;
    validate_password_names(&request.password, &request.display_name)
}

/// Long passwords people still pick, compared ignoring case. Short ones are
/// already refused by the length rule.
pub(crate) const COMMON_PASSWORDS: &[&str] = &[
    "password1234",
    "password12345",
    "password123456",
    "password123!",
    "password1234!",
    "passwordpassword",
    "123456789012",
    "1234567890123",
    "12345678901234",
    "123456789abc",
    "1234567890ab",
    "1q2w3e4r5t6y",
    "qwertyuiop12",
    "qwertyuiopasdf",
    "qwerty123456",
    "qwertyqwerty",
    "asdfghjkl123",
    "1qaz2wsx3edc",
    "iloveyou1234",
    "letmein12345",
    "welcome12345",
    "welcome123456",
    "administrator",
    "changeme1234",
    "abcdefghijkl",
    "abc123abc123",
    "trustno11234",
    "football1234",
    "baseball1234",
    "superman1234",
    "monkey123456",
    "sunshine1234",
    "princess1234",
    "dragon123456",
    "master123456",
    "admin1234567",
];

/// The rules every new password follows (review L7): 12 to 1024 characters,
/// not a well-known password, not mostly the same few characters, and not
/// built from the account's email address.
pub(crate) fn validate_password(password: &str, email: Option<&str>) -> Result<(), ApiError> {
    if password.len() < 12 || password.len() > 1024 {
        return Err(ApiError::bad_request(
            "Password must be between 12 and 1024 characters.",
        ));
    }
    let lowered = password.to_lowercase();
    if COMMON_PASSWORDS.contains(&lowered.as_str()) {
        return Err(ApiError::bad_request(
            "This password is too common. Choose one that is not on lists of well-known passwords.",
        ));
    }
    // A common word with digits or marks added is the same guess (V0.11.34), and so is the product's own name.
    let base = lowered.trim_end_matches(|character: char| !character.is_alphabetic());
    if BASE_WORDS.contains(&base) || lowered.contains("repomemo") {
        return Err(ApiError::bad_request(
            "This password is too common. Choose one that is not on lists of well-known passwords.",
        ));
    }
    if password.chars().collect::<BTreeSet<_>>().len() < 5 {
        return Err(ApiError::bad_request(
            "This password repeats too few characters. Use at least five different ones.",
        ));
    }
    let local_part = email
        .and_then(|email| email.trim().split('@').next())
        .map(str::to_lowercase)
        .filter(|part| part.chars().count() >= 4);
    if local_part.is_some_and(|part| lowered.contains(&part)) {
        return Err(ApiError::bad_request(
            "The password must not contain your email address.",
        ));
    }
    Ok(())
}

/// Words people build passwords from: refused when only digits or marks follow them (V0.11.34). This is a short list written
/// here, not a published list of the most common passwords.
const BASE_WORDS: &[&str] = &[
    "password",
    "passw0rd",
    "passwort",
    "motdepasse",
    "contrasena",
    "qwerty",
    "qwertyuiop",
    "asdfghjkl",
    "azerty",
    "welcome",
    "letmein",
    "admin",
    "administrator",
    "superadmin",
    "changeme",
    "changemenow",
    "iloveyou",
    "monkey",
    "dragon",
    "football",
    "baseball",
    "basketball",
    "sunshine",
    "princess",
    "superman",
    "batman",
    "trustno",
    "starwars",
    "computer",
    "internet",
    "whatever",
    "freedom",
    "master",
    "secret",
    "login",
    "summer",
    "winter",
    "spring",
    "autumn",
    "january",
    "december",
    "company",
    "default",
    "temporary",
    "p@ssword",
    "p@ssw0rd",
];

/// A password must not be built from the person's own name (V0.11.34): any part of it of four letters or more.
pub(crate) fn validate_password_names(password: &str, display_name: &str) -> Result<(), ApiError> {
    let lowered = password.to_lowercase();
    let from_name = display_name
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .any(|part| part.chars().count() >= 4 && lowered.contains(part));
    if from_name {
        return Err(ApiError::bad_request("The password must not contain your name."));
    }
    Ok(())
}

/// How many passwords may be hashed or checked at once: twice the cores. Argon2 takes tens of milliseconds
/// and a lot of memory, so a burst of sign-ins would otherwise fill the blocking pool and the memory.
fn hashing_gate() -> &'static Arc<Semaphore> {
    static GATE: std::sync::OnceLock<Arc<Semaphore>> = std::sync::OnceLock::new();
    GATE.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(2, std::num::NonZeroUsize::get);
        Arc::new(Semaphore::new(cores * 2))
    })
}

/// A place at the hashing gate, or the 429 that tells the caller to come back in a moment.
fn hashing_permit(gate: &Arc<Semaphore>) -> Result<OwnedSemaphorePermit, ApiError> {
    gate.clone().try_acquire_owned().map_err(|_| {
        too_many_requests(
            "The server is busy checking passwords. Try again in a moment.",
            Duration::from_secs(2),
        )
    })
}

/// Argon2 is deliberately slow (tens of milliseconds), so it runs on the
/// blocking pool instead of holding up the async workers, a few at a time
/// ([`hashing_gate`]); past that the answer is 429.
pub(crate) async fn hash_password(password: &str) -> Result<String, ApiError> {
    let password = password.to_owned();
    let permit = hashing_permit(hashing_gate())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::internal)
}

/// Checks the current password a signed-in person types to change their password or email address. Wrong answers are counted
/// against the account like failed sign-ins, and the account's checks are refused while it is locked, so a stolen session cannot
/// be used to guess the password (audit SA-13).
pub(crate) async fn check_current_password(
    state: &AppState,
    user_id: &str,
    password: &str,
    stored_hash: &str,
) -> Result<bool, ApiError> {
    let key = format!("password-check:{user_id}");
    let settings = state.settings();
    if let Some(wait) = state.guards.logins.locked_for(&key) {
        tracing::warn!(target: "audit", user_id = %user_id, "Password check refused: too many wrong passwords");
        return Err(too_many_requests(
            format!("Too many wrong passwords. Try again in {}.", wait_text(wait)),
            wait,
        ));
    }
    if verify_password(password, stored_hash).await? {
        state.guards.logins.clear(&key);
        return Ok(true);
    }
    let locked = state
        .guards
        .logins
        .record_failure(&key, settings.login_max_failures, settings.login_lockout);
    tracing::warn!(target: "audit", user_id = %user_id, locked, "Password check failed");
    Ok(false)
}

pub(crate) async fn verify_password(password: &str, stored_hash: &str) -> Result<bool, ApiError> {
    let password = password.to_owned();
    let stored_hash = stored_hash.to_owned();
    let permit = hashing_permit(hashing_gate())?;
    Ok(tokio::task::spawn_blocking(move || {
        let _permit = permit;
        PasswordHash::new(&stored_hash)
            .ok()
            .and_then(|hash| Argon2::default().verify_password(password.as_bytes(), &hash).ok())
            .is_some()
    })
    .await
    .unwrap_or(false))
}

/// A valid Argon2 hash of a random password nobody knows, checked when an
/// email has no account so that a miss costs as much time as a wrong password.
pub(crate) fn dummy_password_hash() -> &'static str {
    static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HASH.get_or_init(|| {
        let salt = SaltString::generate(&mut OsRng);
        let secret = random_secret();
        Argon2::default()
            .hash_password(secret.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .unwrap_or_default()
    })
}

pub(crate) fn random_secret() -> String {
    let mut bytes = [0_u8; 32];
    rand_core::RngCore::fill_bytes(&mut OsRng, &mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) async fn issue_session(state: &AppState, user: SharedUser) -> Result<TokenResponse, ApiError> {
    let version = state
        .storage
        .user_session_version(&user.id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    let refresh_token = state
        .storage
        .create_refresh_token(&user.id, state.settings().refresh_token_ttl_days)
        .await
        .map_err(ApiError::internal)?;
    issue_token(
        &state.jwt_secret,
        user,
        refresh_token,
        version,
        state.settings().access_token_ttl_minutes,
    )
}

pub(crate) fn issue_token(
    secret: &str,
    user: SharedUser,
    refresh_token: String,
    session_version: i64,
    ttl_minutes: i64,
) -> Result<TokenResponse, ApiError> {
    let now = Utc::now();
    let expires_at = now + ChronoDuration::minutes(ttl_minutes);
    let claims = JwtClaims {
        sub: user.id.clone(),
        email: user.email.clone().unwrap_or_default(),
        iss: JWT_ISSUER.to_owned(),
        iat: now.timestamp() as usize,
        exp: expires_at.timestamp() as usize,
        ver: session_version,
    };
    let access_token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(ApiError::internal)?;
    Ok(TokenResponse {
        access_token,
        refresh_token,
        token_type: "Bearer",
        expires_in: Duration::from_secs(ttl_minutes.max(0) as u64 * 60).as_secs(),
        user,
    })
}

/// V0.2.145 (E11): limits count an IPv6 client by its /64, hashing is capped, and the maps stay bounded.
#[cfg(test)]
mod abuse_tests {
    use super::*;
    use crate::security::{network_key, LoginThrottle, Quota, RateLimiter};
    use std::time::Duration;

    #[test]
    fn an_ipv6_client_is_counted_by_its_slash_64_and_an_ipv4_one_by_itself() {
        assert_eq!(network_key("203.0.113.9"), "203.0.113.9");
        assert_eq!(network_key("2001:db8:1:2:aaaa:bbbb:cccc:dddd"), "2001:db8:1:2::/64");
        assert_eq!(
            network_key("2001:db8:1:2:1111:2222:3333:4444"),
            network_key("2001:db8:1:2:ffff:eeee:dddd:cccc"),
            "one /64 shares one key"
        );
        assert_ne!(network_key("2001:db8:1:2::1"), network_key("2001:db8:1:3::1"));
        assert_eq!(
            network_key("::ffff:203.0.113.9"),
            "203.0.113.9",
            "a mapped IPv4 address is an IPv4 one"
        );
        assert_eq!(network_key("unknown"), "unknown");
        // One /64 shares one budget.
        let limiter = RateLimiter::default();
        let quota = Quota::per_minute(2);
        let key = |address: &str| format!("Login:{}", network_key(address));
        assert!(limiter.check(&key("2001:db8:1:2::1"), quota).is_ok());
        assert!(limiter.check(&key("2001:db8:1:2::2"), quota).is_ok());
        assert!(
            limiter.check(&key("2001:db8:1:2::3"), quota).is_err(),
            "a third address of the /64 is over budget"
        );
        assert!(
            limiter.check(&key("2001:db8:1:9::1"), quota).is_ok(),
            "another /64 has its own"
        );
    }

    #[test]
    fn hashing_is_capped_and_the_answer_is_429() {
        let gate = Arc::new(Semaphore::new(2));
        let first = hashing_permit(&gate).expect("a place");
        let _second = hashing_permit(&gate).expect("a second place");
        let refused = hashing_permit(&gate).expect_err("none left");
        assert_eq!(refused.status, axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert!(refused.retry_after.is_some());
        drop(first);
        assert!(hashing_permit(&gate).is_ok(), "a finished hash frees its place");
    }

    #[test]
    fn the_limiter_maps_cannot_grow_past_their_bound() {
        let limiter = RateLimiter::with_max_keys(20);
        let quota = Quota::per_minute(5);
        for index in 0..500 {
            let _ = limiter.check(&format!("flood:{index}"), quota);
        }
        assert!(limiter.len() <= 20, "{} keys", limiter.len());
        // A key already there is still counted.
        let _ = limiter.check("steady", quota);
        for _ in 0..5 {
            let _ = limiter.check("steady", quota);
        }
        assert!(limiter.check("steady", quota).is_err());

        let throttle = LoginThrottle::with_max_keys(20);
        for index in 0..500 {
            throttle.record_failure(
                &format!("login:{index}@example.com|1.2.3.4"),
                5,
                Duration::from_secs(60),
            );
        }
        assert!(throttle.len() <= 20, "{} keys", throttle.len());
        // A lockout is never evicted to make room.
        for _ in 0..5 {
            throttle.record_failure("login:victim@example.com", 5, Duration::from_secs(600));
        }
        assert!(throttle.locked_for("login:victim@example.com").is_some());
        for index in 0..500 {
            throttle.record_failure(
                &format!("login:more{index}@example.com|5.6.7.8"),
                5,
                Duration::from_secs(600),
            );
        }
        assert!(
            throttle.locked_for("login:victim@example.com").is_some(),
            "the lockout survived the flood"
        );
    }
}

#[cfg(test)]
mod password_rules {
    use super::*;

    #[test]
    fn a_common_word_with_digits_the_product_name_and_ones_own_name_are_refused() {
        for refused in ["password1234", "Welcome2026!!", "administrator1", "my-repomemo-login"] {
            assert!(validate_password(refused, None).is_err(), "{refused}");
        }
        assert!(validate_password("correct horse battery", None).is_ok());
        assert!(validate_password("t7#Qm2vLx9!pRfGd", None).is_ok());
        assert!(validate_password_names("grace-hopper-1906", "Grace Hopper").is_err());
        assert!(validate_password_names("correct horse battery", "Grace Hopper").is_ok());
        assert!(
            validate_password_names("anything at all", "Al Bo").is_ok(),
            "short parts are not compared"
        );
    }
}
