//! The support bundle (V0.12.185): what somebody helping needs to know of a server, in one file an administrator can read before
//! sending it. It is made of figures, settings and places in RepoMemo's own code; text that could name a workspace, a file, a person or
//! an address (messages, folders, hosts) is left out rather than cleaned.

use super::*;

/// The most warnings and errors it holds, newest first.
const LINES: usize = 200;

/// What a warning or an error says without its words: they can quote a name.
fn line(record: &LogRecord) -> Value {
    let numbers: serde_json::Map<String, Value> = record
        .fields
        .split_whitespace()
        .filter_map(|field| field.split_once('='))
        .filter_map(|(name, value)| Some((name.to_owned(), json!(value.parse::<i64>().ok()?))))
        .collect();
    json!({ "at": record.timestamp, "level": record.level, "category": record.category, "place": record.place, "numbers": numbers })
}

pub(crate) async fn support_bundle(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    require_full_system_admin(&subject)?;
    let storage = &state.storage;
    let week_ago = (Utc::now() - chrono::Duration::days(7)).to_rfc3339();
    let mut failures: BTreeMap<(String, &'static str), usize> = BTreeMap::new();
    let (failed, _) = storage
        .list_all_jobs_page(Some("failed"), None, 100)
        .await
        .map_err(map_storage_error)?;
    for job in failed {
        let why = advice(&job.kind, job.error_message.as_deref().unwrap_or_default());
        *failures.entry((job.kind, why)).or_default() += 1;
    }
    let settings: serde_json::Map<String, Value> = settings_response(&state)
        .await?
        .settings
        .into_iter()
        .map(|setting| {
            let value = json!({ "value": setting.value, "changed": setting.overridden });
            (setting.key.to_owned(), value)
        })
        .collect();
    let mut maintenance = json!(maintenance_status(&state));
    if let Some(report) = maintenance["last_report"].as_object_mut() {
        report.remove("database");
    }
    let backups = crate::backup::overview(&state);
    let lines = logs::buffer().map_or_else(Vec::new, |buffer| {
        buffer.query(&LogQuery {
            min_level: Some("warn".to_owned()),
            limit: LINES,
            ..LogQuery::default()
        })
    });
    let bundle = json!({
        "about": "What a RepoMemo server says of itself for support. It holds no text of a workspace, no address, no name and no secret. Read it before you send it.",
        "made_at": Utc::now().to_rfc3339(),
        "server": {
            "version": state.instance.version,
            "build": crate::build_info::BUILD,
            "edition": if state.personal { "personal" } else { "team" },
            "system": state.instance.operating_system,
            "architecture": state.instance.architecture,
            "uptime_seconds": state.instance.started.elapsed().as_secs(),
        },
        "checks": {
            "database_answers": storage.ping().await.is_ok(),
            "disk_free_bytes": crate::quotas::free_disk_bytes(std::path::Path::new(&state.instance.data_dir)),
            "read_only": state.settings().read_only.is_some(),
            "paused": state.work_gate.paused(),
            "backups_kept": backups.backups.len(),
            "newest_backup_at": backups.backups.first().map(|backup| backup.created_at.clone()),
            "maintenance": maintenance,
        },
        "database": storage.database_state().await.map_err(map_storage_error)?,
        "statistics": storage.system_statistics().await.map_err(map_storage_error)?,
        "traffic": state.telemetry.traffic(),
        "slow_statements": storage.slow_statements().await,
        "settings": settings,
        "jobs_of_the_week": storage.job_history(&week_ago).await.map_err(map_storage_error)?,
        "failed_jobs": failures
            .into_iter()
            .map(|((kind, advice), count)| json!({ "kind": kind, "advice": advice, "count": count }))
            .collect::<Vec<_>>(),
        "warnings_and_errors": lines.iter().map(line).collect::<Vec<_>>(),
    });
    audit(
        &state,
        &subject,
        "support_bundle_made",
        "Made a support bundle.".to_owned(),
    )
    .await;
    let name = format!(
        "attachment; filename=\"repomemo-support-{}.json\"",
        Utc::now().format("%Y-%m-%d")
    );
    Ok(([(header::CONTENT_DISPOSITION, name)], Json(bundle)).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_keeps_its_place_and_figures_and_none_of_its_words() {
        let kept = line(&LogRecord {
            sequence: 1,
            timestamp: "2027-01-01T00:00:00Z".to_owned(),
            level: "error",
            target: "repomemo_server::repositories".to_owned(),
            category: "jobs",
            message: "Syncing Payroll failed".to_owned(),
            fields: "path=/srv/payroll email=ada@example.com status=500 workspace_id=0f8f".to_owned(),
            place: "repositories.rs:248".to_owned(),
        });
        assert_eq!(kept["numbers"], json!({ "status": 500 }));
        assert_eq!(kept["place"], "repositories.rs:248");
        let text = kept.to_string().to_lowercase();
        assert!(!text.contains("payroll") && !text.contains("ada@"), "{text}");
    }
}
