//! The commands about workspaces and their repositories.

use super::*;

/// `workspace list`.
pub(super) async fn workspace_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspaces = state.core.list_workspaces().await.map_err(map_storage_error)?;
    let mut rows = Vec::with_capacity(workspaces.len());
    for workspace in &workspaces {
        let overview = state
            .core
            .workspace_overview(workspace.id.clone())
            .await
            .map_err(map_storage_error)?;
        rows.push(json!({
            "id": workspace.id,
            "name": workspace.name,
            "files": overview.artifact_count,
            "memory_cards": overview.memory_card_count,
            "created_at": workspace.created_at,
        }));
    }
    Ok(answer(
        spec,
        format!("{} workspace(s).", rows.len()),
        View::Table {
            columns: &["id", "name", "files", "memory_cards", "created_at"],
        },
        Value::Array(rows),
    ))
}

/// `workspace storage`.
pub(super) async fn workspace_storage(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    if let Some(which) = line.flag("workspace") {
        let workspace = find_workspace(state, &which).await?;
        let files = state
            .storage
            .largest_files(&workspace.id, 20)
            .await
            .map_err(map_storage_error)?;
        let rows = files
            .iter()
            .map(|(title, bytes)| json!({ "file": title, "size": crate::quotas::format_bytes(bytes.unsigned_abs()), "bytes": bytes }))
            .collect::<Vec<_>>();
        return Ok(answer(
            spec,
            format!("The {} largest file(s) of {}.", rows.len(), workspace.name),
            View::Table {
                columns: &["file", "size"],
            },
            Value::Array(rows),
        ));
    }
    let allowance = state.settings().workspace_storage_mb * 1024 * 1024;
    let mut rows = Vec::new();
    for workspace in state.core.list_workspaces().await.map_err(map_storage_error)? {
        let files = state
            .storage
            .workspace_stored_bytes(&workspace.id)
            .await
            .map_err(map_storage_error)?;
        let clones = state
            .core
            .workspace_clone_bytes(&workspace.id)
            .await
            .map_err(map_storage_error)?;
        let total = files.unsigned_abs() + clones;
        rows.push((
            total,
            json!({
                "id": workspace.id,
                "name": workspace.name,
                "files": crate::quotas::format_bytes(files.unsigned_abs()),
                "repository_copies": crate::quotas::format_bytes(clones),
                "used": (allowance > 0).then(|| format!("{} %", total * 100 / allowance)),
                "bytes": total,
            }),
        ));
    }
    rows.sort_by_key(|(total, _)| std::cmp::Reverse(*total));
    let summary = match allowance {
        0 => format!(
            "{} workspace(s), largest first. A workspace has no allowance.",
            rows.len()
        ),
        _ => format!(
            "{} workspace(s), largest first. Each may hold {}.",
            rows.len(),
            crate::quotas::format_bytes(allowance)
        ),
    };
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &["id", "name", "files", "repository_copies", "used"],
        },
        rows.into_iter().map(|(_, row)| row).collect(),
    ))
}

/// `workspace partial`.
pub(super) async fn workspace_partial(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspace = find_workspace(state, &arguments[0]).await?;
    let files = state
        .storage
        .partly_read_files(&workspace.id, &[])
        .await
        .map_err(map_storage_error)?;
    let rows = files
        .into_iter()
        .map(|(id, path, left_out)| json!({ "id": id, "file": path, "not_read": left_out.join(" ") }))
        .collect::<Vec<_>>();
    Ok(answer(
        spec,
        format!("{} file(s) of {} were read in part.", rows.len(), workspace.name),
        View::Table {
            columns: &["file", "not_read"],
        },
        Value::Array(rows),
    ))
}

/// `workspace archive`.
pub(super) async fn workspace_archive(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspace = find_workspace(state, &arguments[0]).await?;
    let archived = match arguments[1].to_lowercase().as_str() {
        "on" => true,
        "off" => false,
        _ => return Err(usage_error(spec, "Say on or off.")),
    };
    let (would, done) = match archived {
        true => ("make {} read-only for everyone and keep all of it", "is read-only now"),
        false => ("open {} for changes again", "can be changed again"),
    };
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would {}.", would.replace("{}", &workspace.name)),
        ));
    }
    let request = crate::workspaces::ArchiveWorkspaceRequest { archived };
    let subject = crate::ManagingSubject(subject.clone());
    let answered =
        crate::workspaces::set_workspace_archived(subject, State(state.clone()), Path(workspace.id), Json(request))
            .await?;
    Ok(applied(
        spec,
        format!("{} {done}.", workspace.name),
        View::Text,
        to_json(answered.0)?,
    ))
}

/// `workspace export`.
pub(super) async fn workspace_export(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspace = find_workspace(state, &arguments[0]).await?;
    let file = crate::workspace_export::archive_filename(&workspace.name);
    let folder = exports_folder(state);
    if !line.yes {
        let bytes = state
            .storage
            .workspace_stored_bytes(&workspace.id)
            .await
            .map_err(map_storage_error)?;
        let size = crate::quotas::format_bytes(bytes.unsigned_abs());
        let folder = folder.display();
        return Ok(dry_run(
            spec,
            format!(
                "Would write {} ({size} of files before compression) to {file} in {folder}.",
                workspace.name
            ),
        ));
    }
    tokio::fs::create_dir_all(&folder).await.map_err(ApiError::internal)?;
    let path = folder.join(&file);
    if path.exists() {
        return Err(ApiError::conflict(format!(
            "{file} is there already. Move or delete it first."
        )));
    }
    let exported = state.core.export_workspace_archive(&workspace.id, &path).await;
    exported.map_err(crate::errors::map_core_error)?;
    let size = tokio::fs::metadata(&path).await.map_or(0, |file| file.len());
    let summary = "Exported the workspace as an archive, from the console.".to_owned();
    let user = &subject.user_id;
    crate::record_workspace_activity(
        state,
        &workspace.id,
        user,
        "workspace_exported",
        "workspace",
        Some(&workspace.id),
        summary,
    )
    .await;
    Ok(applied(
        spec,
        format!(
            "Wrote {} to {} ({}).",
            workspace.name,
            path.display(),
            crate::quotas::format_bytes(size)
        ),
        View::Text,
        json!({ "file": file, "path": path, "bytes": size }),
    ))
}

/// `workspace import`.
pub(super) async fn workspace_import(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let file = &arguments[0];
    // A name only: the console never reaches a file outside the folder.
    if file.contains(['/', '\\', ':']) || file.starts_with('.') {
        return Err(usage_error(
            spec,
            "Give the name of a file in the exports folder, not a path.",
        ));
    }
    let path = exports_folder(state).join(file);
    if !path.is_file() {
        let folder = exports_folder(state).display().to_string();
        return Err(ApiError::not_found(format!(
            "{file} is not in {folder}. Copy the archive there first."
        )));
    }
    let Some(which) = line.flag("organization") else {
        return Err(usage_error(
            spec,
            "Say which organization the workspace goes in with --organization.",
        ));
    };
    let all = state
        .storage
        .list_organizations_for_system_admin(&subject.user_id)
        .await
        .map_err(map_storage_error)?;
    let found = all
        .iter()
        .filter(|one| one.id == which || one.name.eq_ignore_ascii_case(&which))
        .collect::<Vec<_>>();
    let [organization] = found.as_slice() else {
        let several = "Several organizations have that name; use the id.".to_owned();
        return Err(if found.is_empty() {
            ApiError::not_found(format!("No organization has the id or name {which}."))
        } else {
            ApiError::conflict(several)
        });
    };
    let report =
        crate::workspace_import::import_file(state, subject, &path, &organization.id, line.flag("name"), !line.yes)
            .await?;
    let what = format!(
        "{} from {file}: {} file(s), {} memory card(s), {} task(s)",
        report.workspace_name, report.counts.artifacts, report.counts.memory_cards, report.counts.tasks
    );
    if !report.problems.is_empty() {
        return Err(ApiError::bad_request(format!(
            "The archive cannot be imported: {}",
            report.problems.join(" ")
        )));
    }
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("The archive is sound. Would make {what} in {}.", organization.name),
        ));
    }
    Ok(applied(
        spec,
        format!("Made {what} in {}.", organization.name),
        View::Text,
        to_json(report)?,
    ))
}

/// `workspace reindex`.
pub(super) async fn workspace_reindex(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspace = find_workspace(state, &arguments[0]).await?;
    let stale = state
        .core
        .stale_artifact_count(&workspace.id)
        .await
        .map_err(map_storage_error)?;
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would re-index {stale} file(s) of {} that the current indexer has not indexed, as a background job.",
                workspace.name
            ),
        ));
    }
    let (_, job) = crate::index_workspace(subject.clone(), State(state.clone()), Path(workspace.id.clone())).await?;
    Ok(applied(
        spec,
        format!(
            "Re-indexing {stale} file(s) of {} as job {}. Follow it with jobs list.",
            workspace.name, job.0.id
        ),
        View::Text,
        to_json(job.0)?,
    ))
}

/// `repo list`.
pub(super) async fn repo_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let workspaces = match line.flag("workspace") {
        Some(which) => vec![find_workspace(state, &which).await?],
        None => state.core.list_workspaces().await.map_err(map_storage_error)?,
    };
    let mut rows = Vec::new();
    for workspace in &workspaces {
        for source in state
            .core
            .list_repo_sources(&workspace.id)
            .await
            .map_err(map_storage_error)?
        {
            rows.push(json!({
                "id": source.id,
                "name": source.name,
                "workspace": workspace.name,
                "status": source.status,
                "last_synced_at": source.last_synced_at,
                "files": source.file_count,
                "last_error": source.last_error,
            }));
        }
    }
    Ok(answer(
        spec,
        format!("{} repositor(ies).", rows.len()),
        View::Table {
            columns: &[
                "id",
                "name",
                "workspace",
                "status",
                "last_synced_at",
                "files",
                "last_error",
            ],
        },
        Value::Array(rows),
    ))
}

/// `repo sync`.
pub(super) async fn repo_sync(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let (repository, workspace_name) = find_repository(state, &arguments[0]).await?;
    if repository.active_job.is_some() {
        return Err(ApiError::conflict(format!(
            "{} is already syncing; follow it with jobs list.",
            repository.name
        )));
    }
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would sync the repository {} of {workspace_name} ({}, {} files, last synced {}).",
                repository.name,
                repository.status,
                repository.file_count,
                repository.last_synced_at.as_deref().unwrap_or("never")
            ),
        ));
    }
    let job = state
        .repo_sync
        .start(&repository, Some(subject.user_id.clone()))
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::conflict(format!("{} is already syncing.", repository.name)))?;
    Ok(applied(
        spec,
        format!(
            "Syncing {} of {workspace_name} as job {}. Follow it with jobs list.",
            repository.name, job.id
        ),
        View::Text,
        to_json(job)?,
    ))
}
