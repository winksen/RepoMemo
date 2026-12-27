//! Files, folders, search, memory cards and review.

use crate::*;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/workspaces/{workspace_id}/ask", post(ask_workspace))
        .route("/v1/workspaces/{workspace_id}/connections", get(workspace_connections))
        .route("/v1/workspaces/{workspace_id}/decisions", get(workspace_decisions))
        .route(
            "/v1/workspaces/{workspace_id}/glossary",
            get(list_glossary).post(create_glossary_term),
        )
        .route(
            "/v1/workspaces/{workspace_id}/glossary/suggest",
            post(suggest_glossary_terms),
        )
        .route(
            "/v1/workspaces/{workspace_id}/glossary/{term_id}",
            axum::routing::patch(update_glossary_term).delete(delete_glossary_term),
        )
        .route(
            "/v1/workspaces/{workspace_id}/glossary/{term_id}/approve",
            post(approve_glossary_term),
        )
        .route(
            "/v1/workspaces/{workspace_id}/typed-links",
            post(add_typed_link).delete(remove_typed_link),
        )
        .route(
            "/v1/workspaces/{workspace_id}/knowledge-map",
            get(workspace_knowledge_map),
        )
        .route("/v1/workspaces/{workspace_id}/review", get(review::review_queue))
        .route(
            "/v1/workspaces/{workspace_id}/search-feedback",
            get(search_feedback::list_search_feedback).post(search_feedback::submit_search_feedback),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve",
            post(search_feedback::resolve_search_feedback),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-checks",
            get(search_checks::list_search_checks).post(search_checks::add_search_check),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-checks/run",
            post(search_checks::run_search_checks),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-checks/{check_id}",
            delete(search_checks::delete_search_check),
        )
        .route(
            "/v1/workspaces/{workspace_id}/embedding",
            get(embedding_progress::get_embedding_progress).put(embedding_progress::stop_embedding),
        )
        .route(
            "/v1/workspaces/{workspace_id}/digests",
            get(digests::get_digest_settings).put(digests::set_digest_settings),
        )
        .route("/v1/artifacts/{artifact_id}/digest", get(digests::get_file_digest))
        .route("/v1/artifacts/{artifact_id}/related", get(related::list_related_items))
        .route("/v1/workspaces/{workspace_id}/names", get(digests::list_names_in_files))
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}/digest",
            get(digests::get_folder_digest),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-pins",
            get(search_pins::list_search_pins).post(search_pins::add_search_pin),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-pins/{pin_id}",
            delete(search_pins::delete_search_pin),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-pins/{pin_id}/open",
            post(search_pins::open_search_pin),
        )
        .route("/v1/workspaces/{workspace_id}/trash", get(trash::list_trash))
        .route(
            "/v1/workspaces/{workspace_id}/trash/{trash_id}",
            delete(trash::purge_trash_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/trash/{trash_id}/restore",
            post(trash::restore_trash_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review-assignment",
            get(review_ownership::get_assignment).put(review_ownership::assign),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review-assignment/complete",
            post(review_ownership::complete),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review/snoozes",
            put(review::snooze_review_item).delete(review::bring_back_review_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/saved-searches",
            get(list_saved_searches).post(create_saved_search),
        )
        .route("/v1/saved-searches/{search_id}", delete(delete_saved_search))
        .route("/v1/saved-searches/{search_id}/alert", put(set_search_alert))
        .route("/v1/workspaces/{workspace_id}/search-alerts", get(list_search_alerts))
        .route("/v1/saved-searches/{search_id}/sharing", put(set_saved_search_sharing))
        .route("/v1/workspaces/{workspace_id}/artifacts", get(list_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/folders",
            get(list_folders).post(create_folder),
        )
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}",
            axum::routing::patch(rename_folder).delete(delete_folder),
        )
        .route("/v1/artifacts/{artifact_id}/folder", put(move_artifact))
        .route("/v1/artifacts/{artifact_id}/at/{commit}", get(get_artifact_at_commit))
        .route("/v1/artifacts/{artifact_id}/mentions", get(get_artifact_mentions))
        .route("/v1/artifacts/{artifact_id}/file", get(download_artifact_file))
        .route(
            "/v1/artifacts/{artifact_id}/archive",
            get(crate::archive_view::list_archive),
        )
        .route(
            "/v1/artifacts/{artifact_id}/archive-entry",
            get(crate::archive_view::preview_archive_entry),
        )
        .route(
            "/v1/artifacts/{artifact_id}/table-rows",
            get(crate::table_view::artifact_table_rows),
        )
        .route(
            "/v1/artifacts/{artifact_id}/document-preview",
            get(artifact_document_preview),
        )
        .route(
            "/v1/artifacts/{artifact_id}/rendered-preview/status",
            get(rendered_preview_status),
        )
        .route(
            "/v1/artifacts/{artifact_id}/rendered-preview",
            get(rendered_preview_pdf),
        )
        .route("/v1/artifacts/{artifact_id}/open-link", post(create_file_link))
        .route(
            "/v1/workspaces/{workspace_id}/artifacts/index-failures",
            get(list_artifact_index_failures),
        )
        .route("/v1/workspaces/{workspace_id}/artifacts/query", post(query_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/artifacts/text",
            post(create_text_artifact),
        )
        .route("/v1/workspaces/{workspace_id}/artifacts/upload", post(upload_artifact))
        .route(
            "/v1/workspaces/{workspace_id}/uploads",
            post(upload_parts::begin_upload),
        )
        .route(
            "/v1/workspaces/{workspace_id}/uploads/{upload_id}",
            get(upload_parts::upload_progress)
                .put(upload_parts::upload_part)
                .delete(upload_parts::cancel_upload),
        )
        .route(
            "/v1/workspaces/{workspace_id}/uploads/{upload_id}/finish",
            post(upload_parts::finish_upload),
        )
        .route(
            "/v1/artifacts/{artifact_id}",
            get(get_artifact)
                .put(update_artifact)
                .patch(changes::change_artifact)
                .delete(delete_artifact),
        )
        .route("/v1/artifacts/{artifact_id}/passages", get(read_passages))
        .route("/v1/artifacts/{artifact_id}/chunks", get(list_artifact_chunks))
        .route(
            "/v1/artifacts/{artifact_id}/comments",
            get(list_artifact_comments).post(create_artifact_comment),
        )
        .route(
            "/v1/artifacts/{artifact_id}/lifecycle",
            get(get_artifact_lifecycle).put(update_artifact_lifecycle),
        )
        .route(
            "/v1/artifacts/{artifact_id}/lifecycle/history",
            get(list_artifact_lifecycle_events),
        )
        .route(
            "/v1/artifacts/{artifact_id}/labels",
            get(task_labels::get_artifact_labels).put(task_labels::set_artifact_labels),
        )
        .route(
            "/v1/artifacts/{artifact_id}/kind",
            get(get_artifact_kind).put(set_artifact_kind),
        )
        .route(
            "/v1/artifacts/{artifact_id}/decision",
            get(get_artifact_decision).put(set_artifact_decision),
        )
        .route("/v1/artifacts/{artifact_id}/index", post(index_artifact))
        .route(
            "/v1/artifacts/{artifact_id}/follow-up",
            post(follow_ups::create_follow_up),
        )
        .route("/v1/workspaces/{workspace_id}/jobs", get(list_workspace_jobs))
        .route("/v1/jobs/{job_id}", get(get_job))
        .route("/v1/jobs/{job_id}/cancel", post(cancel_job))
        .route(
            "/v1/workspaces/{workspace_id}/retrieval-facets",
            get(get_retrieval_facets),
        )
        .route("/v1/search", post(search_all_workspaces))
        .route("/v1/workspaces/{workspace_id}/search", post(search_workspace))
        .route("/v1/workspaces/{workspace_id}/search/suggestion", get(suggest_search))
        .route("/v1/workspaces/{workspace_id}/search/reading", get(read_search))
        .route("/v1/workspaces/{workspace_id}/search/obstacles", post(search_obstacles))
        .route("/v1/workspaces/{workspace_id}/search/counts", post(search_counts))
        .route(
            "/v1/workspaces/{workspace_id}/search/history",
            get(search_history).delete(clear_search_history),
        )
        .route("/v1/workspaces/{workspace_id}/search/health", get(search_health))
        .route("/v1/workspaces/{workspace_id}/artifacts/bulk", post(bulk_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview",
            get(preview_folder_move),
        )
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}/move",
            post(move_folder),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions",
            get(list_artifact_versions).post(upload_artifact_version),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions/{version}",
            get(get_artifact_version_text),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions/{version}/restore",
            post(restore_artifact_version),
        )
        .route("/v1/artifacts/{artifact_id}/code-owners", get(get_artifact_code_owners))
        .route(
            "/v1/artifacts/{artifact_id}/review-requests",
            post(request_artifact_review),
        )
        .route("/v1/artifacts/{artifact_id}/compare", get(compare_artifact_versions))
        .route("/v1/workspaces/{workspace_id}/symbols", get(search_symbols))
        .route("/v1/workspaces/{workspace_id}/symbols/usages", get(symbol_usages))
        .route(
            "/v1/workspaces/{workspace_id}/memory-cards",
            get(list_memory_cards).post(create_memory_card),
        )
        .route(
            "/v1/workspaces/{workspace_id}/memory-cards/search",
            post(search_memory_cards),
        )
        .route(
            "/v1/memory-cards/{card_id}",
            get(get_memory_card)
                .put(update_memory_card)
                .patch(changes::change_memory_card)
                .delete(delete_memory_card),
        )
        .route("/v1/memory-cards/{card_id}/export", get(export_memory_card))
        .route(
            "/v1/memory-cards/{card_id}/approval",
            get(approvals::status)
                .post(approvals::approve)
                .delete(approvals::withdraw),
        )
        .route("/v1/memory-cards/{card_id}/changes", get(memory_history::card_changes))
        .route(
            "/v1/memory-cards/{card_id}/revisions/{revision}/source",
            get(memory_history::cited_source),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions",
            get(memory_history::list_revisions),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions/compare",
            get(memory_history::compare_revisions),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions/{revision}/restore",
            post(memory_history::restore_revision),
        )
}
