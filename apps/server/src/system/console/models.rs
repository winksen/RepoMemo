//! The commands about AI connections and embeddings.

use super::*;

/// `ai list`.
pub(super) async fn ai_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, .. } = run;
    let connections = state
        .storage
        .list_cairn_connections()
        .await
        .map_err(map_storage_error)?;
    let models = state.storage.list_cairn_models(None).await.map_err(map_storage_error)?;
    let rows = connections
        .iter()
        .map(|connection| {
            let models = models.iter().filter(|model| model.connection_id == connection.id);
            let models = models.map(|model| format!("{} ({})", model.model_id, model.purpose));
            json!({
                "name": connection.name,
                "address": connection.base_url,
                "where": connection.locality,
                "state": if connection.enabled { "on" } else { "off" },
                "key": if connection.has_key { "set" } else { "none" },
                "models": models.collect::<Vec<_>>().join(", "),
            })
        })
        .collect::<Vec<_>>();
    Ok(answer(
        spec,
        format!("{} connection(s).", rows.len()),
        View::Table {
            columns: &["name", "address", "where", "state", "key", "models"],
        },
        Value::Array(rows),
    ))
}

/// `ai test`.
pub(super) async fn ai_test(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let connections = state
        .storage
        .list_cairn_connections()
        .await
        .map_err(map_storage_error)?;
    let connection = connections
        .into_iter()
        .find(|connection| connection.id == arguments[0] || connection.name.eq_ignore_ascii_case(&arguments[0]))
        .ok_or_else(|| ApiError::not_found("No connection has that name; ai list shows them."))?;
    let Json(tested) =
        crate::cairn_connections::test_connection(subject.clone(), State(state.clone()), Path(connection.id)).await?;
    let tested = to_json(tested)?;
    Ok(answer(
        spec,
        format!("{}: {}", connection.name, shown(&tested["message"])),
        View::Text,
        tested,
    ))
}

/// `ai check`.
pub(super) async fn ai_check(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let connections = state
        .storage
        .list_cairn_connections()
        .await
        .map_err(map_storage_error)?;
    let models = state.storage.list_cairn_models(None).await.map_err(map_storage_error)?;
    let on = |id: &str| connections.iter().any(|known| known.enabled && known.id == id);
    let models = models
        .into_iter()
        .filter(|model| model.enabled && on(&model.connection_id))
        .collect::<Vec<_>>();
    let connections = connections
        .iter()
        .filter(|connection| connection.enabled)
        .collect::<Vec<_>>();
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would try {} connection(s) and {} model(s) with short questions of its own.",
                connections.len(),
                models.len()
            ),
        ));
    }
    let mut rows = Vec::new();
    for connection in connections {
        let id = Path(connection.id.clone());
        let tested = crate::cairn_connections::test_connection(subject.clone(), State(state.clone()), id).await;
        let (works, message) = match tested {
            Ok(Json(tested)) => {
                let tested = to_json(tested)?;
                let works = tested["reachable"] == true && tested["key_accepted"] != false;
                (works, shown(&tested["message"]))
            }
            Err(error) => (false, error.message),
        };
        rows.push(json!({ "connection": connection.name, "model": "", "works": works, "message": message }));
        for model in models.iter().filter(|model| model.connection_id == connection.id) {
            let id = Path(model.id.clone());
            let tested = crate::cairn_models::test_model(subject.clone(), State(state.clone()), id).await;
            let (works, message) = match tested {
                Ok(Json(tested)) => {
                    let tested = to_json(tested)?;
                    (tested["success"] == true, shown(&tested["message"]))
                }
                Err(error) => (false, error.message),
            };
            rows.push(json!({
                "connection": connection.name, "model": model.model_id, "works": works, "message": message,
            }));
        }
    }
    let failed = rows.iter().filter(|row| row["works"] == false).count();
    Ok(applied(
        spec,
        format!("Tried {}: {failed} did not work.", rows.len()),
        View::Table {
            columns: &["connection", "model", "works", "message"],
        },
        Value::Array(rows),
    ))
}

/// `embeddings rebuild`.
pub(super) async fn embeddings_rebuild(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspace = find_workspace(state, &arguments[0]).await?;
    let plan = state
        .core
        .embedding_rebuild_plan(&workspace.id)
        .await
        .map_err(map_storage_error)?;
    let Some(model) = plan.model.as_deref() else {
        return Err(ApiError::conflict(format!(
            "{} has no enabled embedding provider, so there is nothing to rebuild the vectors with. Set one up in the workspace settings first.",
            workspace.name
        )));
    };
    let allowance = if plan.daily_limit == 0 {
        String::new()
    } else {
        let days = (plan.provider_calls + i64::from(plan.daily_limit) - 1) / i64::from(plan.daily_limit);
        if days > 1 {
            format!(
                " That is more than the workspace's daily allowance of {} background AI calls: it finishes over {days} days.",
                plan.daily_limit
            )
        } else {
            String::new()
        }
    };
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would remove {} stored vector(s) of {} and embed its {} passage(s) again with {model}, in about {} provider call(s). Search by meaning is partial until it finishes; keyword search is not affected.{allowance}",
                plan.stored_vectors, workspace.name, plan.passages, plan.provider_calls
            ),
        ));
    }
    let running = state
        .storage
        .list_workspace_jobs(&workspace.id, Some("embedding"), Some("running"), 5)
        .await
        .map_err(map_storage_error)?;
    if !running.is_empty() {
        return Err(ApiError::conflict(format!(
            "An embedding pass of {} is running (job {}). Let it finish, or stop it with jobs cancel, then rebuild.",
            workspace.name, running[0].id
        )));
    }
    let removed = state
        .core
        .clear_embeddings(&workspace.id)
        .await
        .map_err(map_storage_error)?;
    state.embedding_queue.request(&workspace.id);
    Ok(applied(
        spec,
        format!(
            "Removed {removed} vector(s) of {}; its {} passage(s) are being embedded again with {model}. Follow it with jobs list.{allowance}",
            workspace.name, plan.passages
        ),
        View::Text,
        json!({ "workspace_id": workspace.id, "removed": removed, "passages": plan.passages, "model": model }),
    ))
}
