//! The server's routes, by area (V0.11.62). Each module returns a `Router` with the body limits of its own routes; the
//! layers that apply to all of them, and the event streams that have no time limit, are added in `lib.rs`.

use crate::*;

mod auth;
mod cairn;
mod evidence;
mod integrations;
mod projects;
mod system;
mod tasks;
mod workspaces;

pub(crate) fn by_area(personal: bool) -> Router<AppState> {
    let local = if personal { auth::local_routes() } else { Router::new() };
    Router::new()
        .merge(local)
        .merge(auth::routes())
        .merge(system::routes())
        .merge(cairn::routes())
        .merge(integrations::routes())
        .merge(projects::routes())
        .merge(tasks::routes())
        .merge(evidence::routes())
        .merge(workspaces::routes())
}
