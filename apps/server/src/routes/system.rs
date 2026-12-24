//! Health and the administration of the server.

use crate::*;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/v1/instance", get(instance::get_branding))
        .route("/v1/openapi.json", get(openapi))
        .route("/v1/system/instance", put(instance::put_branding))
        .route("/v1/system/read-only", put(read_only::set_read_only))
        .route("/health/ready", get(readiness))
        .route("/v1/system/users/{user_id}/mfa-reset", post(mfa::admin_reset))
        .route("/v1/system/identity/groups/preview", post(identity::preview_groups))
        .route(
            "/v1/system/identity",
            get(identity::get_provider).put(identity::save_provider),
        )
        .route("/v1/system/identity/check", post(identity::check_provider))
        .route("/v1/system/tokens", get(access::token_inventory))
        .route("/v1/system/tokens/{token_id}", delete(access::admin_revoke_token))
        .route("/v1/system/overview", get(system::overview))
        .route("/v1/system/support-bundle", get(system::support_bundle))
        .route("/v1/system/slow-statements", get(system::slow_statements))
        .route("/v1/system/usage", get(system::usage))
        .route("/v1/system/users", get(system::list_users))
        .route("/v1/system/service-accounts", post(access::create_service_account))
        .route(
            "/v1/system/service-accounts/{user_id}/tokens",
            post(access::create_service_token),
        )
        .route("/v1/system/users/{user_id}/system-admin", put(system::set_system_admin))
        .route("/v1/system/users/{user_id}/app-admin", put(system::set_app_admin))
        .route("/v1/system/users/{user_id}/cairn-admin", put(system::set_cairn_admin))
        .route(
            "/v1/system/users/{user_id}/sessions/end",
            post(system::end_user_sessions),
        )
        .route("/v1/system/users/{user_id}/unlock", post(system::unlock_user))
        .route("/v1/system/users/{user_id}/deactivate", post(system::deactivate_user))
        .route(
            "/v1/system/users/{user_id}/offboarding",
            get(system::offboarding_preview),
        )
        .route("/v1/system/users/{user_id}/offboard", post(system::offboard_user))
        .route("/v1/system/users/{user_id}/reactivate", post(system::reactivate_user))
        .route("/v1/system/users/{user_id}/anonymize", post(system::anonymize_user))
        .route(
            "/v1/system/users/{user_id}/password-reset",
            post(access::issue_password_reset),
        )
        .route(
            "/v1/system/settings",
            get(system::get_settings).put(system::update_settings),
        )
        .route("/v1/system/settings/{key}", delete(system::reset_setting))
        .route("/v1/system/environment/detach", post(system::detach_environment))
        .route("/v1/system/logs", get(system::logs))
        .route("/v1/system/logs/files", get(system::log_files))
        .route("/v1/system/logs/files/{day}", get(system::download_log_file))
        .route("/v1/system/audit", get(system::audit_events))
        .route("/v1/system/audit/export", get(audit_export::export_audit))
        .route("/v1/system/audit/verify", get(audit_export::verify_audit))
        .route("/v1/system/jobs", get(system::jobs))
        .route("/v1/system/jobs/{job_id}/retry", post(system::retry_job))
        .route("/v1/system/maintenance", get(system::get_maintenance))
        .route("/v1/system/maintenance/run", post(system::run_maintenance))
        .route("/v1/system/backups", get(backup::list).post(backup::create))
        .route("/v1/system/backups/copy", post(backup::copy_now))
        .route("/v1/system/backups/{name}", delete(backup::delete))
        .route("/v1/system/backups/{name}/restore", post(backup::restore))
        .route("/v1/system/backups/{name}/reseal", post(backup::reseal))
        .route("/v1/system/metrics", get(system::metrics))
        .route("/v1/system/mail", get(mail::get_mail).put(mail::put_mail))
        .route("/v1/system/mail/outbox", get(mail::list_outbox))
        .route("/v1/system/mail/test", post(mail::test_mail))
        .route(
            "/v1/system/console",
            get(system::console::welcome).post(system::console::run),
        )
}
