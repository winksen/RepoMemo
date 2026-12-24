//! Projects and milestones.

use crate::*;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/workspaces/{workspace_id}/projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route(
            "/v1/projects/{project_id}",
            get(projects::get_project)
                .put(projects::update_project)
                .patch(changes::change_project),
        )
        .route("/v1/projects/{project_id}/brief", get(projects::get_project_brief))
        .route(
            "/v1/projects/{project_id}/references",
            post(projects::add_project_reference),
        )
        .route(
            "/v1/projects/{project_id}/references/{reference_id}",
            delete(projects::remove_project_reference),
        )
        .route(
            "/v1/workspaces/{workspace_id}/projects/citing",
            get(projects::list_projects_citing),
        )
        .route("/v1/projects/{project_id}/archive", post(projects::archive_project))
        .route("/v1/projects/{project_id}/restore", post(projects::restore_project))
        .route(
            "/v1/projects/{project_id}/updates",
            get(project_updates::list_project_updates).post(project_updates::publish_project_update),
        )
        .route(
            "/v1/projects/{project_id}/update-draft",
            get(project_updates::get_project_update_draft),
        )
        .route(
            "/v1/project-updates/{update_id}",
            get(project_updates::get_project_update),
        )
        .route(
            "/v1/project-updates/{update_id}/retract",
            post(project_updates::retract_project_update),
        )
        .route(
            "/v1/projects/{project_id}/milestones",
            get(milestones::list_milestones).post(milestones::create_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}",
            get(milestones::get_milestone)
                .put(milestones::update_milestone)
                .delete(milestones::delete_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}/complete",
            post(milestones::complete_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}/reopen",
            post(milestones::reopen_milestone),
        )
}
