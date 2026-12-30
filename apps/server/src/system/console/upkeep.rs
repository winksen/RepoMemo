//! The commands that keep the data safe and in order: backups, the audit chain, maintenance, mail and the database.

use super::*;

/// `backup list`.
pub(super) async fn backup_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, .. } = run;
    let overview = crate::backup::overview_with_keys(state).await;
    let status = &overview.status;
    let summary = match (status.running, status.message.as_deref()) {
        (true, _) => format!("A {} is running.", status.operation.unwrap_or("backup")),
        (false, Some(message)) => message.to_owned(),
        (false, None) => format!("{} backup(s) kept in {}.", overview.backups.len(), overview.directory),
    };
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &[
                "name",
                "created_at",
                "version",
                "trigger",
                "database_bytes",
                "blob_count",
                "blob_bytes",
                "includes_key",
                "sealed_with",
            ],
        },
        to_json(overview.backups)?,
    ))
}

/// `backup create`.
pub(super) async fn backup_create(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    if !line.yes {
        return Ok(dry_run(
            spec,
            "Would back up the database, the stored files and the key file into the backups folder of the data folder.",
        ));
    }
    crate::system::require_full_system_admin(subject)?;
    crate::backup::start_backup(state, "manual")?;
    Ok(applied(
        spec,
        "The backup started. Check it with backup list.",
        View::Text,
        Value::Null,
    ))
}

/// `backup restore`.
pub(super) async fn backup_restore(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let (name, environment) = (&arguments[0], arguments[1].trim());
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would restore {name} into a new environment folder named {environment}."),
        ));
    }
    crate::system::require_full_system_admin(subject)?;
    crate::backup::start_restore(state, name, environment, None)?;
    Ok(applied(
        spec,
        format!("Restoring {name} into {environment}. Check it with backup list; attach it from the environment menu when it is done."),
        View::Text,
        Value::Null,
    ))
}

/// `backup reseal`.
pub(super) async fn backup_reseal(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let name = &arguments[0];
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would seal the backup {name} again with the current REPOMEMO_BACKUP_KEY."),
        ));
    }
    crate::system::require_full_system_admin(subject)?;
    crate::backup::start_reseal(state, name)?;
    Ok(applied(
        spec,
        format!("Sealing {name} again with the current key. Check it with backup list."),
        View::Text,
        Value::Null,
    ))
}

/// `backup delete`.
pub(super) async fn backup_delete(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let name = &arguments[0];
    if !line.yes {
        return Ok(dry_run(spec, format!("Would delete the backup {name}.")));
    }
    crate::system::require_full_system_admin(subject)?;
    crate::backup::delete_backup(state, name).await?;
    Ok(applied(
        spec,
        format!("Deleted the backup {name}."),
        View::Text,
        Value::Null,
    ))
}

/// `audit verify`.
pub(super) async fn audit_verify(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let found = state.storage.verify_audit_chain().await.map_err(ApiError::internal)?;
    let summary = match &found.first_break {
        None => format!("The chain holds over {} events.", found.checked),
        Some(first) => format!(
            "The chain breaks at the event of {} ({}).",
            first.created_at, first.reason
        ),
    };
    Ok(answer(spec, summary, View::Text, to_json(found)?))
}

/// `maintenance status`.
pub(super) async fn maintenance_status(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    let status = crate::system::get_maintenance(subject.clone(), State(state.clone()))
        .await?
        .0;
    let summary = if status.running {
        "Maintenance is running."
    } else {
        "Maintenance is idle."
    };
    Ok(answer(spec, summary, View::Facts, maintenance_facts(&status)))
}

/// `maintenance run`.
pub(super) async fn maintenance_run(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    if !line.yes {
        let mut unused = "no stored file, since deleting unused ones is off".to_owned();
        if state.settings().maintenance.blob_gc {
            let grace = chrono::Duration::from_std(crate::maintenance::BLOB_GRACE).unwrap_or_default();
            let found = state
                .storage
                .unused_blobs(grace, crate::maintenance::BLOB_BATCH)
                .await
                .map_err(ApiError::internal)?;
            let size: i64 = found.iter().map(|(_, size)| size).sum();
            unused = format!(
                "{} stored file(s) nothing refers to ({})",
                found.len(),
                bytes(&json!(size))
            );
        }
        return Ok(dry_run(
            spec,
            format!("Would run a full maintenance pass now: expired sessions, old jobs and {unused} deleted, failed indexing retried, database checkpoint."),
        ));
    }
    let status = crate::system::run_maintenance(subject.clone(), State(state.clone()))
        .await?
        .0;
    let failures = status.last_report.as_ref().map_or(0, |report| report.failures);
    let summary = if failures > 0 {
        format!("Maintenance finished with {failures} failed step(s); see logs --category jobs.")
    } else {
        "Maintenance finished.".to_owned()
    };
    Ok(applied(spec, summary, View::Facts, maintenance_facts(&status)))
}

/// `mail status`.
pub(super) async fn mail_status(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, .. } = run;
    let overview = crate::mail::overview(state, 10).await?;
    let settings = &overview.settings;
    let summary = if !settings.configured {
        "Mail is not set up.".to_owned()
    } else if settings.enabled {
        format!("Mail is on, through {}:{}.", settings.host, settings.port)
    } else {
        "Mail is saved but switched off.".to_owned()
    };
    Ok(answer(
        spec,
        summary,
        View::Facts,
        json!([
            [
                "Server",
                format!("{}:{} ({})", settings.host, settings.port, settings.security)
            ],
            ["Sender", settings.from_address],
            [
                "Signs in as",
                if settings.username.is_empty() {
                    "no sign-in".to_owned()
                } else {
                    settings.username.clone()
                }
            ],
            ["Password saved", settings.password_set],
            ["Waiting in the outbox", overview.queued_count],
            ["Sent in the last day", overview.sent_last_day],
            ["Failed in the last day", overview.failed_last_day],
        ]),
    ))
}

/// `mail test`.
pub(super) async fn mail_test(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let address = arguments[0].trim().to_owned();
    if !repomemo_mail::valid_address(&address) {
        return Err(ApiError::bad_request("That is not a valid email address."));
    }
    if !line.yes {
        return Ok(dry_run(spec, format!("Would queue a test message to {address}.")));
    }
    let entry = crate::mail::send_test(state, subject, &address).await?;
    Ok(applied(
        spec,
        format!("Queued a test message to {address}. See its result with mail status or in System › Settings › Mail."),
        View::Text,
        to_json(entry)?,
    ))
}

/// `data check`.
pub(super) async fn data_check(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    if !line.yes {
        return Ok(dry_run(
            spec,
            "Would read every record and look for every stored file. What people wrote is only reported.",
        ));
    }
    let found = state.storage.check_consistency().await.map_err(map_storage_error)?;
    let summary = if found.is_empty() {
        "The records agree with each other and every stored file is there.".to_owned()
    } else {
        format!("{}.", found.join(".\n"))
    };
    Ok(applied(spec, summary, View::Text, to_json(found)?))
}

/// `data analyze`.
pub(super) async fn data_analyze(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    if !line.yes {
        return Ok(dry_run(
            spec,
            "Would read a sample of every table and write the database's own statistics. No record changes.",
        ));
    }
    let done = state.storage.optimize().await.map_err(map_storage_error)?;
    Ok(applied(
        spec,
        format!("{}.", done.join(".\n")),
        View::Text,
        to_json(done)?,
    ))
}

/// `data migrations`.
pub(super) async fn data_migrations(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, .. } = run;
    let steps = state.storage.migration_states().await.map_err(map_storage_error)?;
    let waiting = steps.iter().filter(|step| step.applied_at.is_none()).count();
    let summary = match (waiting, steps.first()) {
        (0, Some(newest)) => format!("The database is up to date, at step {}.", newest.version),
        _ => format!("{waiting} step(s) are not taken yet; the next start takes them."),
    };
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &["version", "description", "applied_at"],
        },
        to_json(steps)?,
    ))
}

/// `data rebuild`.
pub(super) async fn data_rebuild(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    crate::system::require_full_system_admin(subject)?;
    if !line.yes {
        return Ok(dry_run(
            spec,
            "Would build the search tables again, then index every file of the server again in the background. Search works meanwhile.",
        ));
    }
    state.storage.rebuild_search_tables().await.map_err(map_storage_error)?;
    let files = state.storage.forget_index().await.map_err(map_storage_error)?;
    state.index_queue.resume_pending().await;
    Ok(applied(
        spec,
        format!("The search tables are built. {files} file(s) are indexed again in the background; status shows how many wait."),
        View::Text,
        json!({ "files": files }),
    ))
}
