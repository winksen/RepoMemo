//! The events a webhook can send (V0.12.182): the one table the server, the settings and the guide are made from.
//! `scripts/build-webhook-events.mjs` writes `docs/WEBHOOK_EVENTS.md` from it, so keep each entry in this shape.

/// One event, and what its `data` holds. Identifiers and counts only, never a title or a text.
pub struct OutboundEvent {
    pub name: &'static str,
    /// When it is sent.
    pub when: &'static str,
    /// Each field of `data`: its name, what it is, and an example as JSON.
    pub fields: &'static [(&'static str, &'static str, &'static str)],
}

pub const OUTBOUND_EVENTS: &[OutboundEvent] = &[
    OutboundEvent {
        name: "ping",
        when: "Somebody pressed *Send a test* on the endpoint",
        fields: &[],
    },
    OutboundEvent {
        name: "connector.sync_completed",
        when: "A connector finished copying from its tracker or drive",
        fields: &[(
            "connector_id",
            "The connector",
            "\"5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d\"",
        )],
    },
    OutboundEvent {
        name: "connector.sync_failed",
        when: "A connector could not finish copying",
        fields: &[(
            "connector_id",
            "The connector",
            "\"5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d\"",
        )],
    },
    OutboundEvent {
        name: "connector.quarantined",
        when: "A connector lost its access, so what it copied is held back",
        fields: &[
            (
                "connector_id",
                "The connector",
                "\"5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d\"",
            ),
            (
                "reason",
                "`access_revoked`, `access_denied` or `not_found`",
                "\"access_denied\"",
            ),
            ("items", "How many items are held back", "42"),
        ],
    },
    OutboundEvent {
        name: "connector.released",
        when: "An administrator let what a connector copied be read again",
        fields: &[(
            "connector_id",
            "The connector",
            "\"5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d\"",
        )],
    },
    OutboundEvent {
        name: "file.created",
        when: "A file was added",
        fields: &[
            (
                "id",
                "The file; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"evidence_uploaded\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "file.updated",
        when: "A file was changed",
        fields: &[
            (
                "id",
                "The file; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"artifact_updated\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "file.deleted",
        when: "A file was deleted",
        fields: &[
            (
                "id",
                "The file; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"artifact_deleted\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "memory_card.created",
        when: "A memory card was added",
        fields: &[
            (
                "id",
                "The memory card; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"memory_created\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "memory_card.updated",
        when: "A memory card was changed",
        fields: &[
            (
                "id",
                "The memory card; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"memory_updated\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "memory_card.deleted",
        when: "A memory card was deleted",
        fields: &[
            (
                "id",
                "The memory card; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"memory_deleted\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "decision.updated",
        when: "The status, the date or the deciders of a decision were set",
        fields: &[
            (
                "id",
                "The file that holds the decision",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"decision_set\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "project.created",
        when: "A project was added",
        fields: &[
            (
                "id",
                "The project; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"project_created\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "project.updated",
        when: "A project, one of its milestones or its updates changed, or it was archived or restored",
        fields: &[
            (
                "id",
                "The project; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"milestone_completed\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "task.created",
        when: "A task was added",
        fields: &[
            (
                "id",
                "The task; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"task_created\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "task.updated",
        when: "A task was changed",
        fields: &[
            (
                "id",
                "The task; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"task_updated\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "task.deleted",
        when: "A task was deleted",
        fields: &[
            (
                "id",
                "The task; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"task_deleted\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "comment.created",
        when: "A comment was added",
        fields: &[
            ("on", "`file` or `task`: what the comment is on", "\"task\""),
            ("on_id", "That file or task", "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\""),
            (
                "action",
                "What was done, as the activity log names it",
                "\"task_commented\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "comment.updated",
        when: "A comment was changed",
        fields: &[
            ("on", "`file` or `task`: what the comment is on", "\"task\""),
            ("on_id", "That file or task", "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\""),
            (
                "action",
                "What was done, as the activity log names it",
                "\"comment_updated\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "comment.deleted",
        when: "A comment was deleted",
        fields: &[
            ("on", "`file` or `task`: what the comment is on", "\"task\""),
            ("on_id", "That file or task", "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\""),
            (
                "action",
                "What was done, as the activity log names it",
                "\"comment_deleted\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "repository.synced",
        when: "The files of a linked repository were brought up to date; [changes since](API.md) says which",
        fields: &[
            (
                "id",
                "The repository; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"repository_synced\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
    OutboundEvent {
        name: "repository.sync_failed",
        when: "The files of a linked repository could not be brought up to date",
        fields: &[
            (
                "id",
                "The repository; `null` when several changed at once",
                "\"9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21\"",
            ),
            (
                "action",
                "What was done, as the activity log names it",
                "\"repository_sync_failed\"",
            ),
            (
                "actor_user_id",
                "Who did it; `null` for the server itself",
                "\"1c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            ),
        ],
    },
];

/// The event of that name.
pub fn outbound_event(name: &str) -> Option<&'static OutboundEvent> {
    OUTBOUND_EVENTS.iter().find(|event| event.name == name)
}

/// The event an entry of the activity log is sent as (V0.12.183), if any, by its action. Every way of changing something writes
/// that log, so this is the one place events come from.
pub(crate) fn event_of_activity(action: &str, subject_type: &str) -> Option<&'static str> {
    Some(match (action, subject_type) {
        ("evidence_uploaded" | "evidence_stored" | "trash_restored", "artifact") | ("directory_imported", _) => {
            "file.created"
        }
        (
            "artifact_updated"
            | "evidence_moved"
            | "evidence_kind_changed"
            | "evidence_lifecycle_updated"
            | "review_assigned"
            | "review_completed",
            "artifact",
        ) => "file.updated",
        ("artifact_deleted", "artifact") => "file.deleted",
        ("memory_created" | "trash_restored", "memory_card") => "memory_card.created",
        (
            "memory_updated"
            | "memory_restored"
            | "memory_approved"
            | "memory_approval_withdrawn"
            | "review_assigned"
            | "review_completed",
            "memory_card",
        ) => "memory_card.updated",
        ("memory_deleted", "memory_card") => "memory_card.deleted",
        ("decision_set", _) => "decision.updated",
        ("project_created", _) => "project.created",
        (_, "project") => "project.updated",
        ("task_created" | "tasks_imported", _) => "task.created",
        ("task_deleted", _) => "task.deleted",
        ("task_commented", "task") => "comment.created",
        (_, "task") => "task.updated",
        ("comment_added", "artifact") => "comment.created",
        ("comment_updated", "artifact") => "comment.updated",
        ("comment_deleted", "artifact") => "comment.deleted",
        ("repository_synced", _) => "repository.synced",
        ("repository_sync_failed", _) => "repository.sync_failed",
        _ => return None,
    })
}

/// What such an event says.
pub(crate) fn data_of_activity(
    event: &str,
    action: &str,
    subject_type: &str,
    subject_id: Option<&str>,
    actor_user_id: Option<&str>,
) -> serde_json::Value {
    if event.starts_with("comment.") {
        let on = if subject_type == "task" { "task" } else { "file" };
        return serde_json::json!({ "on": on, "on_id": subject_id, "action": action, "actor_user_id": actor_user_id });
    }
    serde_json::json!({ "id": subject_id, "action": action, "actor_user_id": actor_user_id })
}

/// Whether `data` has the fields the table says, no more and no fewer.
pub(crate) fn fits(event: &OutboundEvent, data: &serde_json::Value) -> bool {
    data.as_object().is_some_and(|data| {
        data.len() == event.fields.len() && event.fields.iter().all(|(name, _, _)| data.contains_key(*name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_activity_log_says_is_sent_with_the_fields_of_its_event() {
        for (action, subject, expected) in [
            ("evidence_uploaded", "artifact", Some("file.created")),
            ("trash_restored", "memory_card", Some("memory_card.created")),
            ("decision_set", "artifact", Some("decision.updated")),
            ("milestone_completed", "project", Some("project.updated")),
            ("tasks_bulk_updated", "task", Some("task.updated")),
            ("task_commented", "task", Some("comment.created")),
            ("comment_deleted", "artifact", Some("comment.deleted")),
            ("repository_synced", "repository", Some("repository.synced")),
            // Reading, asking and administration are nobody else's business.
            ("mcp_read", "workspace", None),
            ("member_removed", "user", None),
        ] {
            let event = event_of_activity(action, subject);
            assert_eq!(event, expected, "{action}");
            if let Some(event) = event {
                let data = data_of_activity(event, action, subject, None, None);
                assert!(fits(outbound_event(event).unwrap(), &data), "{event}");
            }
        }
    }

    #[test]
    fn each_event_is_named_once_and_its_examples_are_json() {
        for (index, event) in OUTBOUND_EVENTS.iter().enumerate() {
            assert!(
                OUTBOUND_EVENTS[..index].iter().all(|other| other.name != event.name),
                "{}",
                event.name
            );
            let data: serde_json::Map<_, _> = event
                .fields
                .iter()
                .map(|(name, _, example)| ((*name).to_owned(), serde_json::from_str(example).unwrap()))
                .collect();
            assert!(fits(event, &data.into()), "{}", event.name);
        }
        let released = outbound_event("connector.released").unwrap();
        assert!(!fits(released, &serde_json::json!({})));
        assert!(!fits(
            released,
            &serde_json::json!({ "connector_id": "c", "name": "Ops" })
        ));
    }
}
