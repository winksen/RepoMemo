//! Organizations, workspaces and who may open them.

use crate::*;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/organizations", get(list_organizations).post(create_organization))
        .route("/v1/organizations/{organization_id}", put(update_organization))
        .route(
            "/v1/organizations/{organization_id}/overview",
            get(organization_overview),
        )
        .route(
            "/v1/organizations/{organization_id}/members",
            get(list_organization_members).put(upsert_organization_member),
        )
        .route(
            "/v1/organizations/{organization_id}/invitations",
            get(access::list_organization_invitations).post(access::create_organization_invitation),
        )
        .route(
            "/v1/organizations/{organization_id}/members/{user_id}",
            delete(remove_organization_member),
        )
        .route("/v1/dashboard", get(dashboard))
        .route("/v1/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/v1/workspaces/{workspace_id}",
            put(update_workspace).delete(delete_workspace),
        )
        .route("/v1/workspaces/{workspace_id}/archive", put(set_workspace_archived))
        .route("/v1/workspaces/{workspace_id}/cleanup", post(clean_up_workspace))
        .route("/v1/workspaces/{workspace_id}/icon", put(update_workspace_icon))
        .route("/v1/workspaces/{workspace_id}/color", put(update_workspace_color))
        .route(
            "/v1/organizations/{organization_id}/templates",
            get(organization_templates::list_organization_templates)
                .put(organization_templates::save_organization_template),
        )
        .route(
            "/v1/organizations/{organization_id}/templates/{template_id}/versions",
            get(organization_templates::organization_template_versions),
        )
        .route("/v1/templates", get(templates::list_templates))
        .route("/v1/templates/{template_id}", get(templates::template_detail))
        .route(
            "/v1/workspaces/{workspace_id}/template",
            get(templates::workspace_template).put(templates::update_workspace_template),
        )
        .route(
            "/v1/workspaces/{workspace_id}/template/file",
            get(templates::export_workspace_template),
        )
        .route("/v1/workspaces/{workspace_id}/overview", get(workspace_overview))
        .route("/v1/workspaces/{workspace_id}/metrics", get(workspace_metrics))
        .route(
            "/v1/workspaces/{workspace_id}/capabilities",
            get(workspace_capabilities),
        )
        .route(
            "/v1/workspaces/{workspace_id}/mention-suggestions",
            get(suggest_mentions),
        )
        .route(
            "/v1/workspaces/{workspace_id}/onboarding",
            get(onboarding::get_onboarding).put(onboarding::set_onboarding_dismissed),
        )
        .route(
            "/v1/workspaces/{workspace_id}/export",
            get(workspace_export::export_workspace),
        )
        .route("/v1/workspaces/{workspace_id}/health", get(health::workspace_health))
        .route(
            "/v1/workspaces/{workspace_id}/health/actions",
            post(health::apply_health_action),
        )
        .route("/v1/workspaces/{workspace_id}/activity", get(list_workspace_activity))
        .route("/v1/workspaces/{workspace_id}/bulk-read", post(bulk_read::bulk_read))
        .route(
            "/v1/workspaces/{workspace_id}/changes",
            get(bulk_read::workspace_changes),
        )
        .route(
            "/v1/workspaces/{workspace_id}/activity/calendar",
            get(workspace_activity_calendar),
        )
        .route(
            "/v1/workspaces/{workspace_id}/members",
            get(list_workspace_members).put(upsert_workspace_member),
        )
        .route(
            "/v1/workspaces/{workspace_id}/invitations",
            get(access::list_workspace_invitations).post(access::create_workspace_invitation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/members/{user_id}",
            delete(remove_workspace_member),
        )
        .route("/v1/shared-files/{token}/{filename}", get(shared_file_by_link))
        .route(
            "/v1/comments/{comment_id}",
            put(update_artifact_comment).delete(delete_artifact_comment),
        )
        .route("/v1/workspaces/{workspace_id}/index", post(index_workspace))
        .route("/v1/workspaces/{workspace_id}/effective-access", get(effective_access))
        .route("/v1/workspaces/{workspace_id}/guests", get(list_guests))
        .route(
            "/v1/workspaces/{workspace_id}/guests/{user_id}/expiry",
            put(set_guest_expiry),
        )
        .route(
            "/v1/workspaces/{workspace_id}/access-policy/preview",
            post(preview_access_policy),
        )
        .route(
            "/v1/workspaces/{workspace_id}/access-policy",
            get(get_access_policy).put(set_access_policy),
        )
        .route(
            "/v1/workspaces/{workspace_id}/transfer-ownership",
            post(transfer_workspace_ownership),
        )
        .route(
            "/v1/organizations/{organization_id}/transfer-ownership",
            post(transfer_organization_ownership),
        )
        .route(
            "/v1/workspaces/{workspace_id}/approval-policy",
            get(approvals::get_policy).put(approvals::set_policy),
        )
}
