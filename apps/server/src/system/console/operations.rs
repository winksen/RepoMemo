//! The commands about the running server: its state, templates, jobs, settings and logs.

use super::*;

/// `help`.
pub(super) async fn help(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { spec, arguments, .. } = run;
    let wanted = arguments.join(" ").to_lowercase();
    let rows = COMMANDS
        .iter()
        .filter(|command| {
            wanted.is_empty() || command.name == wanted || command.name.starts_with(&format!("{wanted} "))
        })
        .map(|command| json!({"command": command.usage, "summary": command.summary, "changes": command.changes}))
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return Err(ApiError::bad_request(format!(
            "{wanted} is not a command. Type help to list them."
        )));
    }
    Ok(answer(
        spec,
        "Commands that change something are dry runs until you add --yes.",
        View::Table {
            columns: &["command", "summary", "changes"],
        },
        Value::Array(rows),
    ))
}

/// `templates list`.
pub(super) async fn templates_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, .. } = run;
    let files = state.template_files();
    let mut rows: Vec<Value> = files
        .templates
        .iter()
        .map(|template| {
            json!({
                "id": template.id,
                "name": template.name,
                "version": template.version,
                "source": template_source(template),
                "state": "available",
            })
        })
        .collect();
    for problem in &files.problems {
        for issue in &problem.issues {
            rows.push(json!({
                "id": "-",
                "name": problem.file,
                "version": "-",
                "source": "custom file",
                "state": format!("left out: {}", template_issue_text(issue)),
            }));
        }
    }
    let left_out = files.problems.len();
    let summary = format!(
        "{} template(s) available{}{}.",
        files.templates.len(),
        match &files.folder {
            Some(folder) => format!(", {} added from {folder}", files.loaded.len()),
            None => ", no REPOMEMO_TEMPLATES_DIR set".to_owned(),
        },
        if left_out > 0 {
            format!("; {left_out} file(s) left out")
        } else {
            String::new()
        }
    );
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &["id", "name", "version", "source", "state"],
        },
        Value::Array(rows),
    ))
}

/// `templates reload`.
pub(super) async fn templates_reload(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run { state, spec, line, .. } = run;
    let Some(folder) = state.template_files().folder.clone() else {
        return Err(ApiError::bad_request(
            "No folder of templates is set (REPOMEMO_TEMPLATES_DIR).",
        ));
    };
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would read the template files of {folder} again."),
        ));
    }
    let (loaded, left_out) = crate::templates::reload(state, folder.into())
        .await
        .map_err(ApiError::internal)?;
    let summary = format!("Read the folder again: {loaded} template(s) added, {left_out} file(s) left out.");
    Ok(applied(spec, summary, View::Text, Value::Null))
}

/// `templates show`.
pub(super) async fn templates_show(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, spec, arguments, ..
    } = run;
    let id = arguments[0].to_lowercase();
    let detail = state.core.template_detail(&id).ok_or_else(|| {
        ApiError::not_found(format!(
            "No template has the id {}. templates list shows them.",
            arguments[0]
        ))
    })?;
    let files = state.template_files();
    let listed = files.templates.iter().find(|template| template.id == id);
    let source = listed.map_or_else(|| "unknown".to_owned(), template_source);
    let list = |items: &[String]| {
        if items.is_empty() {
            "none".to_owned()
        } else {
            items.join(", ")
        }
    };
    let renamed: Vec<String> = detail
        .labels
        .sections
        .iter()
        .chain(&detail.labels.artifact_types)
        .map(|(from, to)| format!("{from} → {to}"))
        .collect();
    let boosts = detail.ranking.boosts.len();
    let facts = json!([
        ["Name", detail.template.name],
        [
            "Id · version",
            format!("{} · {}", detail.template.id, detail.template.version)
        ],
        ["Source", source],
        ["Summary", detail.template.summary],
        ["Tabs", list(&detail.sections.primary)],
        ["Under More", list(&detail.sections.more)],
        ["Opens on", detail.sections.landing],
        ["Renamed", list(&renamed)],
        ["Overview cards", list(&detail.overview.cards)],
        [
            "Dashboard headline",
            detail.overview.headline.clone().unwrap_or_else(|| "none".to_owned())
        ],
        [
            "Evidence ledger",
            format!(
                "{} view; first: {}",
                detail.evidence.default_view,
                list(&detail.evidence.types_first)
            )
        ],
        [
            "Assistant",
            format!(
                "first: {}; {} suggestion(s); {} phrase(s); {}",
                list(&detail.assistant.order),
                detail.assistant.suggestions.len(),
                detail.assistant.phrases.len(),
                detail
                    .assistant
                    .focus
                    .as_deref()
                    .map_or("no focus line".to_owned(), |focus| format!("focus: {focus}"))
            )
        ],
        ["Retrieval chips", list(&detail.retrieval.type_chips)],
        [
            "Search",
            format!(
                "verified x{}; {boosts} boost(s){}",
                detail.ranking.verified,
                detail.ranking.recency.as_ref().map_or(String::new(), |recency| format!(
                    "; recent evidence up to x{} (half-life {} days)",
                    recency.max_factor, recency.half_life_days
                ))
            )
        ],
        [
            "Health checks",
            format!(
                "{}{}",
                list(&detail.health.detectors),
                detail
                    .health
                    .stale_after_days
                    .map_or(String::new(), |days| format!(" (stale after {days} days)"))
            )
        ],
        [
            "Review queue",
            if detail.review.order.is_empty() {
                "mixed, oldest first".to_owned()
            } else {
                list(&detail.review.order)
            }
        ],
        [
            "Map first",
            format!(
                "files: {}; links: {}",
                list(&detail.map.coverage_first),
                list(&detail.map.relations_first)
            )
        ],
        [
            "Repository links",
            format!(
                "{} include, {} exclude pattern(s)",
                detail.repositories.include.len(),
                detail.repositories.exclude.len()
            )
        ],
    ]);
    Ok(answer(
        spec,
        format!("{} ({}).", detail.template.name, detail.template.id),
        View::Facts,
        facts,
    ))
}

/// `status`.
pub(super) async fn status(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    let overview = to_json(crate::system::overview(subject.clone(), State(state.clone())).await?.0)?;
    let (instance, statistics, storage) = (&overview["instance"], &overview["statistics"], &overview["storage"]);
    let (background, traffic) = (&overview["background"], &overview["traffic"]);
    let maintenance = if background["maintenance"]["running"] == true {
        "running".to_owned()
    } else {
        shown(&background["maintenance"]["next_run_at"])
    };
    let facts = json!([
        ["Version", instance["version"]],
        [
            "Host",
            format!(
                "{} ({}, {})",
                shown(&instance["host_name"]),
                shown(&instance["operating_system"]),
                shown(&instance["architecture"])
            )
        ],
        ["Address", instance["bind_address"]],
        ["Data folder", instance["data_dir"]],
        ["Uptime", duration(instance["uptime_seconds"].as_u64().unwrap_or(0))],
        [
            "People · active sessions",
            format!("{} · {}", statistics["user_count"], statistics["active_session_count"])
        ],
        [
            "Organizations · workspaces",
            format!(
                "{} · {}",
                statistics["organization_count"], statistics["workspace_count"]
            )
        ],
        [
            "Database (+ write-ahead log)",
            format!(
                "{} · {} (+ {})",
                storage["database"]["backend"].as_str().unwrap_or_default(),
                bytes(&storage["database_bytes"]),
                bytes(&storage["write_ahead_log_bytes"])
            )
        ],
        ["Stored files", bytes(&storage["blob_bytes"])],
        ["Indexing queued", background["indexing_queued"]],
        [
            "Embedding workspaces waiting",
            background["embedding_workspaces_waiting"]
        ],
        ["Repository syncs running", background["repository_syncs_running"]],
        ["Open event streams", background["open_event_streams"]],
        ["Next maintenance", maintenance],
        [
            "Requests since start (last hour)",
            format!("{} ({})", traffic["requests"], traffic["requests_last_hour"])
        ],
        [
            "Server errors · rate limited",
            format!("{} · {}", traffic["server_errors"], traffic["rate_limited"])
        ],
    ]);
    Ok(answer(
        spec,
        format!(
            "RepoMemo {} up for {}.",
            shown(&instance["version"]),
            duration(instance["uptime_seconds"].as_u64().unwrap_or(0))
        ),
        View::Facts,
        facts,
    ))
}

/// `jobs list`.
pub(super) async fn jobs_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    let status = line.flag("status").map(|status| status.to_lowercase());
    let jobs = crate::system::jobs(
        subject.clone(),
        State(state.clone()),
        Query(JobsQuery {
            status: status.clone(),
            limit: Some(line.limit(50)?),
            cursor: None,
        }),
    )
    .await?
    .1
     .0;
    let summary = format!(
        "{} {}job(s), newest first.",
        jobs.len(),
        status.map(|status| format!("{status} ")).unwrap_or_default()
    );
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &[
                "id",
                "kind",
                "workspace_name",
                "status",
                "stage",
                "progress_current",
                "progress_total",
                "updated_at",
                "error_message",
            ],
        },
        to_json(jobs)?,
    ))
}

/// `jobs pause`, `jobs resume`, `jobs drain`.
pub(super) async fn jobs_gate(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    crate::system::require_full_system_admin(subject)?;
    let pause = spec.name != "jobs resume";
    let all = "all".to_owned();
    let kind = arguments.first().unwrap_or(&all).to_lowercase();
    let keys = PAUSES
        .iter()
        .filter(|(name, _)| kind == "all" || *name == kind)
        .map(|(_, key)| *key)
        .collect::<Vec<_>>();
    if keys.is_empty() {
        return Err(usage_error(spec, format!("{kind} is not a kind of work.")));
    }
    let what = if kind == "all" {
        "every kind of background work"
    } else {
        kind.as_str()
    };
    if !line.yes {
        let verb = if pause { "pause" } else { "let go on" };
        let running = state.work_gate.running();
        return Ok(dry_run(
            spec,
            format!("Would {verb} {what}. {running} piece(s) of work run now."),
        ));
    }
    let values = keys.iter().map(|key| ((*key).to_owned(), json!(pause))).collect();
    let _ = crate::system::update_settings(
        as_session(subject.clone())?,
        State(state.clone()),
        Json(UpdateSettingsRequest { values }),
    )
    .await?;
    let running = match spec.name {
        "jobs drain" => state.work_gate.finished(std::time::Duration::from_secs(20)).await,
        _ => state.work_gate.running(),
    };
    let summary = match (pause, running) {
        (false, _) => format!("Let {what} go on."),
        (true, 0) => format!("Paused {what}. Nothing runs, so the server can be stopped."),
        (true, _) => format!("Paused {what}. {running} piece(s) of work still run and are finished."),
    };
    Ok(applied(
        spec,
        summary,
        View::Text,
        json!({ "paused": state.work_gate.paused(), "running": running }),
    ))
}

/// `jobs retry`.
pub(super) async fn jobs_retry(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let kind = arguments[0].to_lowercase();
    if kind != "all" && !RETRIED_KINDS.contains(&kind.as_str()) {
        return Err(usage_error(
            spec,
            format!("{kind} is not a kind of job that can be run again."),
        ));
    }
    let failed = state
        .storage
        .list_all_jobs(Some("failed"), 1_000)
        .await
        .map_err(map_storage_error)?;
    // One for each file, source or workspace: an older failure of the same thing is history.
    let mut seen = std::collections::HashSet::new();
    let jobs = failed
        .into_iter()
        .filter(|job| (kind == "all" || job.kind == kind) && crate::system::retryable(job))
        .filter(|job| {
            seen.insert((
                job.kind.clone(),
                job.workspace_id.clone(),
                job.source_id.clone(),
                job.artifact_id.clone(),
            ))
        })
        .take(200)
        .collect::<Vec<_>>();
    if jobs.is_empty() {
        return Ok(answer(
            spec,
            "No failed job of that kind can be run again.",
            View::Text,
            json!({ "started": 0, "refused": [] }),
        ));
    }
    if !line.yes {
        return Ok(dry_run(spec, format!("Would run {} failed job(s) again.", jobs.len())));
    }
    let (mut started, mut refused) = (0, Vec::new());
    for job in jobs {
        match crate::system::retry_job(
            subject.clone().clone(),
            State(state.clone()).clone(),
            Path(job.id.clone()),
        )
        .await
        {
            Ok(_) => started += 1,
            Err(error) => refused.push(json!({ "job": job.id, "reason": error.message })),
        }
    }
    let left = if refused.is_empty() {
        String::new()
    } else {
        format!(" {} could not be; --json says why.", refused.len())
    };
    Ok(applied(
        spec,
        format!("Runs {started} failed job(s) again.{left}"),
        View::Text,
        json!({ "started": started, "refused": refused }),
    ))
}

/// `jobs cancel`.
pub(super) async fn jobs_cancel(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let job = state
        .storage
        .get_job(&arguments[0])
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::not_found("The job was not found."))?;
    if !matches!(job.status.as_str(), "pending" | "running") {
        return Err(ApiError::conflict(format!(
            "That job is {}; only pending and running jobs can be stopped.",
            job.status
        )));
    }
    if job.cancel_requested {
        return Err(ApiError::conflict("That job is already stopping."));
    }
    crate::require_workspace_write(state, subject, &job.workspace_id).await?;
    let what = format!(
        "the {} job {} ({}, {})",
        job.kind.replace('_', " "),
        job.id,
        job.status,
        job.stage.replace('_', " ")
    );
    if !line.yes {
        return Ok(dry_run(spec, format!("Would stop {what}.")));
    }
    let job = crate::cancel_job(subject.clone(), State(state.clone()), Path(job.id))
        .await?
        .0;
    Ok(applied(
        spec,
        format!("Asked {what} to stop; it stops at its next step."),
        View::Text,
        to_json(job)?,
    ))
}

/// `settings list`.
pub(super) async fn settings_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    let settings = to_json(
        crate::system::get_settings(subject.clone(), State(state.clone()))
            .await?
            .0,
    )?;
    let rows = settings["settings"].as_array().cloned().unwrap_or_default();
    let changed = rows.iter().filter(|row| row["overridden"] == true).count();
    Ok(answer(
        spec,
        format!("{} settings, {changed} changed from the server default.", rows.len()),
        View::Table {
            columns: &["key", "value", "default_value", "unit", "source", "group"],
        },
        Value::Array(rows),
    ))
}

/// `settings set`.
pub(super) async fn settings_set(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let (key, typed) = (arguments[0].as_str(), arguments[1].as_str());
    let setting = spec_of(key)?;
    let value = match setting.kind {
        SettingKind::Boolean => match typed.to_lowercase().as_str() {
            "true" | "on" | "yes" => json!(true),
            "false" | "off" | "no" => json!(false),
            _ => return Err(ApiError::bad_request(format!("{key} is on or off."))),
        },
        SettingKind::Integer => typed.parse::<i64>().map(|number| json!(number)).map_err(|_| {
            ApiError::bad_request(format!(
                "{key} is a whole number from {} to {}.",
                setting.min, setting.max
            ))
        })?,
        SettingKind::Choice => json!(typed.to_lowercase()),
    };
    let current = read_setting(&state.settings(), key);
    apply_setting(&mut (*state.settings()).clone(), key, &value).map_err(ApiError::bad_request)?;
    let unit = if setting.unit.is_empty() {
        String::new()
    } else {
        format!(" {}", setting.unit)
    };
    if current == value {
        return Ok(answer(
            spec,
            format!("{} is already {}{unit}.", setting.label, shown(&value)),
            View::Text,
            Value::Null,
        ));
    }
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would change {} from {}{unit} to {}{unit}.",
                setting.label,
                shown(&current),
                shown(&value)
            ),
        ));
    }
    let values = BTreeMap::from([(key.to_owned(), value.clone())]);
    let _ = crate::system::update_settings(
        as_session(subject.clone())?,
        State(state.clone()),
        Json(UpdateSettingsRequest { values }),
    )
    .await?;
    Ok(applied(
        spec,
        format!("{} is now {}{unit}.", setting.label, shown(&value)),
        View::Text,
        Value::Null,
    ))
}

/// `settings reset`.
pub(super) async fn settings_reset(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let key = arguments[0].as_str();
    let setting = spec_of(key)?;
    let (current, default) = (
        read_setting(&state.settings(), key),
        read_setting(&state.runtime.defaults, key),
    );
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would restore the default of {}: {} → {}.",
                setting.label,
                shown(&current),
                shown(&default)
            ),
        ));
    }
    let _ =
        crate::system::reset_setting(as_session(subject.clone())?, State(state.clone()), Path(key.to_owned())).await?;
    Ok(applied(
        spec,
        format!("{} is back to its default, {}.", setting.label, shown(&default)),
        View::Text,
        Value::Null,
    ))
}

/// `logs`.
pub(super) async fn logs_show(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    let level = line.flag("level").map(|level| level.to_lowercase());
    if let Some(level) = level.as_deref().filter(|level| !LOG_LEVELS.contains(level)) {
        return Err(usage_error(
            spec,
            format!("{level} is not a level; use one of {}.", LOG_LEVELS.join(", ")),
        ));
    }
    let category = line.flag("category").map(|category| category.to_lowercase());
    if let Some(category) = category
        .as_deref()
        .filter(|key| !CATEGORIES.iter().any(|known| known.key == *key))
    {
        let known = CATEGORIES.iter().map(|known| known.key).collect::<Vec<_>>().join(", ");
        return Err(usage_error(
            spec,
            format!("{category} is not a kind of log; use one of {known}."),
        ));
    }
    let query = LogsQuery {
        level,
        audit: false,
        category,
        workspace: line.flag("workspace"),
        q: line.flag("grep"),
        after: match line.flag("after") {
            Some(value) => Some(value.parse::<u64>().map_err(|_| {
                usage_error(
                    spec,
                    "--after is the sequence number of the last event you have.".to_owned(),
                )
            })?),
            None => None,
        },
        limit: Some(line.limit(50)? as usize),
        day: line.flag("day"),
    };
    let logs = to_json(
        crate::system::logs(subject.clone(), State(state.clone()), Query(query))
            .await?
            .0,
    )?;
    let records = logs["records"].as_array().cloned().unwrap_or_default();
    let summary = if logs["capturing"] == false {
        "This server is not capturing logs in memory; read them from its console or log collector.".to_owned()
    } else {
        let source = if logs["source"] == "file" {
            "that day's file"
        } else {
            "memory"
        };
        format!("{} event(s) from {source}, newest first.", records.len())
    };
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &[
                "sequence",
                "timestamp",
                "level",
                "category",
                "target",
                "message",
                "fields",
            ],
        },
        Value::Array(records),
    ))
}
