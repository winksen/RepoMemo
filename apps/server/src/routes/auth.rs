//! Setting up, signing in, and what belongs to the signed-in person.

use crate::*;

/// The personal edition's own sign-in (V0.11.253). It is added only under that profile, so a team server answers `404`.
pub(super) fn local_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/local/proof", get(crate::personal::local_proof))
        .route(
            "/v1/local/session",
            post(crate::personal::local_session).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/local/lock",
            get(crate::personal::get_lock).put(crate::personal::put_lock),
        )
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/setup", get(setup::get_status))
        .route(
            "/v1/setup/verify-code",
            post(setup::verify_code).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/setup/admin",
            post(setup::create_admin).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/setup/checks", get(setup::checks))
        .route("/v1/setup/complete", post(setup::complete))
        .route(
            "/v1/auth/register",
            post(register).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/login",
            post(login).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/refresh",
            post(refresh_session).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/logout",
            post(logout).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/auth/logout-all", post(logout_everywhere))
        .route("/v1/auth/sessions", get(auth::list_sessions))
        .route("/v1/me/export", get(crate::personal_export::export_my_data))
        .route("/v1/auth/sessions/{session_id}/end", post(auth::end_session))
        .route("/v1/auth/identity", get(identity::public_provider))
        .route("/v1/auth/identity/start", post(identity::start))
        .route("/v1/profile/mfa", get(mfa::status))
        .route("/v1/profile/mfa/start", post(mfa::start))
        .route("/v1/profile/mfa/confirm", post(mfa::confirm))
        .route("/v1/profile/mfa/disable", post(mfa::disable))
        .route("/v1/profile/mfa/recovery-codes", post(mfa::regenerate_codes))
        .route("/v1/auth/identity/callback", get(identity::callback))
        .route(
            "/v1/auth/identity/backchannel-logout",
            post(identity::backchannel_logout).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/auth/identity/complete", post(identity::complete))
        .route("/v1/profile/identity", get(identity::links).post(identity::start_link))
        .route(
            "/v1/auth/forgot-password",
            post(access::forgot_password).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/verify-email",
            post(verification::verify_email).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/profile/email/verify", post(verification::resend))
        .route("/v1/profile/email", put(verification::change_email))
        .route(
            "/v1/auth/password-reset/preview",
            post(access::preview_password_reset).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/password-reset",
            post(access::complete_password_reset).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/invitations/preview",
            post(access::preview_invitation).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/invitations/accept",
            post(access::accept_invitation).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/invitations/{invitation_id}", delete(access::revoke_invitation))
        .route(
            "/v1/profile/tokens",
            get(access::list_tokens).post(access::create_token),
        )
        .route("/v1/profile/tokens/{token_id}", delete(access::revoke_token))
        .route(
            "/v1/profile/tokens/{token_id}/workspaces",
            put(access::set_token_workspaces),
        )
        .route(
            "/v1/profile/cairn",
            get(cairn_preferences::get_preferences).put(cairn_preferences::save_preferences),
        )
        .route("/v1/profile/ai-keys", get(own_ai_keys::list_own_ai_keys))
        .route(
            "/v1/profile/ai-keys/{connection_id}",
            put(own_ai_keys::save_own_ai_key).delete(own_ai_keys::remove_own_ai_key),
        )
        .route("/v1/session", get(session))
        .route("/v1/profile", get(get_profile).put(update_profile))
        .route("/v1/profile/password", post(change_profile_password))
        .route(
            "/v1/profile/notification-preferences",
            get(profile::get_notification_preferences).put(profile::set_notification_preference),
        )
        .route("/v1/profile/tasks", get(list_profile_tasks))
        .route("/v1/profile/work", get(my_work::my_work))
        .merge(avatars::routes())
        .route("/v1/notifications", get(list_notifications))
        .route("/v1/notifications/read-all", post(mark_all_notifications_read))
        .route("/v1/notifications/{notification_id}/read", post(mark_notification_read))
}
