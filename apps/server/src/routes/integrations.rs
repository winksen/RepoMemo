//! Webhooks, outbound calls, chat, connectors, imports, repositories, publications and public pages.

use crate::*;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/workspaces/{workspace_id}/repositories",
            get(repositories::list_repositories).post(repositories::connect_repository),
        )
        .route(
            "/v1/workspaces/{workspace_id}/repositories/check",
            post(repositories::check_repository),
        )
        .route(
            "/v1/repositories/{source_id}",
            get(repositories::get_repository)
                .put(repositories::update_repository)
                .delete(repositories::delete_repository),
        )
        .route(
            "/v1/workspaces/{workspace_id}/connectors",
            get(connectors::list_connectors).post(connectors::connect_connector),
        )
        .route(
            "/v1/workspaces/{workspace_id}/connectors/check",
            post(connectors::check_connector),
        )
        .route(
            "/v1/connectors/{source_id}",
            get(connectors::get_connector).delete(connectors::delete_connector),
        )
        .route("/v1/connectors/{source_id}/sync", post(connectors::sync_connector))
        .route("/v1/connectors/{source_id}/token", put(connectors::set_connector_token))
        .route(
            "/v1/connectors/{source_id}/release",
            post(connectors::release_connector),
        )
        .route(
            "/v1/workspaces/{workspace_id}/outbound-endpoints",
            get(outbound::list_endpoints).post(outbound::create_endpoint),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}",
            put(outbound::update_endpoint).delete(outbound::delete_endpoint),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/secret",
            post(outbound::rotate_secret),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/deliveries",
            get(outbound::list_deliveries),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/test",
            post(outbound::test_endpoint),
        )
        .route(
            "/v1/workspaces/{workspace_id}/chat-destinations",
            get(chat::list_destinations).post(chat::create_destination),
        )
        .route(
            "/v1/chat-destinations/{id}",
            put(chat::update_destination).delete(chat::delete_destination),
        )
        .route("/v1/chat-destinations/{id}/test", post(chat::test_destination))
        .route("/v1/chat-destinations/{id}/digest", post(chat::send_digest_now))
        .route(
            "/v1/workspaces/{workspace_id}/imports/confluence",
            post(confluence_import::import_confluence).layer(DefaultBodyLimit::max(directory_import::body_limit())),
        )
        .route(
            "/v1/workspaces/{workspace_id}/imports/directory",
            post(directory_import::import_directory).layer(DefaultBodyLimit::max(directory_import::body_limit())),
        )
        .route(
            "/v1/artifacts/{artifact_id}/publication-preview",
            post(publications::preview),
        )
        .route("/v1/artifacts/{artifact_id}/publication", post(publications::publish))
        .route(
            "/v1/publications/{id}/public-preview",
            get(publications::public_preview),
        )
        .route("/v1/publications/{id}/withdraw", post(publications::withdraw))
        .route("/v1/publications/{id}/republish", post(publications::republish))
        .route("/public", get(public_site::index))
        .route("/public/p/{slug}", get(public_site::read))
        .route("/public/search", get(public_site::search))
        .route("/v1/workspaces/{workspace_id}/publications", get(publications::list))
        .route(
            "/v1/artifacts/{artifact_id}/follow-ups",
            get(follow_ups::list_follow_ups),
        )
        .route("/v1/repositories/{source_id}/sync", post(repositories::sync_repository))
        .route(
            "/v1/repositories/{source_id}/token",
            put(repositories::set_repository_token).delete(repositories::clear_repository_token),
        )
        .route(
            "/v1/repositories/{source_id}/deploy-key",
            put(repositories::set_repository_deploy_key),
        )
        .route(
            "/v1/repositories/{source_id}/webhook",
            post(webhooks::create_repository_webhook).delete(webhooks::delete_repository_webhook),
        )
        .route(
            "/v1/repositories/{source_id}/webhook/deliveries",
            get(webhooks::list_repository_webhook_deliveries),
        )
        .route(
            "/v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend",
            post(webhooks::resend_repository_webhook_delivery),
        )
        .route(
            "/v1/connectors/{source_id}/webhook/deliveries",
            get(webhooks::list_connector_webhook_deliveries),
        )
        .route(
            "/v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend",
            post(webhooks::resend_connector_webhook_delivery),
        )
        .route(
            "/v1/webhooks/repositories/{source_id}",
            post(webhooks::receive_repository_webhook).layer(DefaultBodyLimit::max(webhooks::MAX_BODY_BYTES)),
        )
        .route(
            "/v1/connectors/{source_id}/webhook",
            post(webhooks::create_connector_webhook).delete(webhooks::delete_connector_webhook),
        )
        .route(
            "/v1/webhooks/connectors/{source_id}",
            post(webhooks::receive_connector_webhook).layer(DefaultBodyLimit::max(webhooks::MAX_BODY_BYTES)),
        )
        .route(
            "/v1/repositories/{source_id}/files",
            get(repositories::list_repository_files),
        )
        .route(
            "/v1/repositories/{source_id}/detail",
            get(repositories::get_repository_detail),
        )
        .route(
            "/v1/repositories/{source_id}/summary",
            post(repositories::summarize_repository),
        )
}
