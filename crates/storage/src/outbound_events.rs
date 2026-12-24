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
];

/// The event of that name.
pub fn outbound_event(name: &str) -> Option<&'static OutboundEvent> {
    OUTBOUND_EVENTS.iter().find(|event| event.name == name)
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
