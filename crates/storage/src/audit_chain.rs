//! Tamper-evident audit (V0.11.38): system audit events are chained by hash. Every event is sealed in the order it was written,
//! with the hash of the one before it, so that changing, removing or inserting one shows when the chain is checked.
//!
//! What the chain cannot see: the removal of the newest events or of the oldest ones (retention removes those itself), and a
//! change made by someone who can also recompute every later hash. A copy of the newest hash kept elsewhere closes the first.

use super::*;
use sha2::{Digest, Sha256};

/// What an audit event is made of, as the hash reads it.
pub struct SealedFields<'a> {
    pub seq: i64,
    pub prev_hash: &'a str,
    pub id: &'a str,
    pub created_at: &'a str,
    pub actor: &'a str,
    pub action: &'a str,
    pub detail: &'a str,
}

/// The hash of one event. Every part is preceded by its length, so that moving text from one part to the next changes it.
pub fn event_hash(fields: &SealedFields<'_>) -> String {
    let seq = fields.seq.to_string();
    let mut hasher = Sha256::new();
    for part in [
        fields.prev_hash,
        seq.as_str(),
        fields.id,
        fields.created_at,
        fields.actor,
        fields.action,
        fields.detail,
    ] {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part.as_bytes());
    }
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The first place the chain does not hold.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AuditBreak {
    pub id: String,
    pub created_at: String,
    /// `changed`, `missing_before` or `unsealed`.
    pub reason: String,
}

/// What checking the chain found.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AuditVerification {
    /// How many events were read.
    pub checked: i64,
    /// The newest hash, to keep somewhere else if the removal of newest events matters.
    pub head: Option<String>,
    pub first_break: Option<AuditBreak>,
}

type ChainRow = (
    i64,
    Option<String>,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
);

impl StorageEngine {
    /// Seals the events that are not in the chain yet, in the order they were written.
    pub async fn seal_audit_events(&self) -> Result<u64> {
        let mut transaction = self.db.begin().await?;
        // Two servers on one PostgreSQL would read the same head and both write the next number.
        if transaction.backend() == dialect::Backend::Postgres {
            transaction
                .query("LOCK TABLE system_audit_events IN SHARE ROW EXCLUSIVE MODE")
                .execute()
                .await?;
        }
        let written = match transaction.backend() {
            dialect::Backend::Sqlite => "rowid",
            dialect::Backend::Postgres => "created_at, id",
        };
        let head: Option<(i64, String)> = transaction
            .query("SELECT seq, hash FROM system_audit_events WHERE seq IS NOT NULL ORDER BY seq DESC LIMIT 1")
            .fetch_optional_as()
            .await?;
        let (mut seq, mut previous) = head.unwrap_or((0, String::new()));
        let waiting: Vec<(String, String, Option<String>, String, String)> = transaction.query(
            format!("SELECT id, created_at, actor_user_id, action, detail FROM system_audit_events WHERE seq IS NULL ORDER BY {written}"),
        )
        .fetch_all_as()
        .await?;
        let sealed = waiting.len() as u64;
        for (id, created_at, actor, action, detail) in waiting {
            seq += 1;
            let actor = actor.unwrap_or_default();
            let hash = event_hash(&SealedFields {
                seq,
                prev_hash: &previous,
                id: &id,
                created_at: &created_at,
                actor: &actor,
                action: &action,
                detail: &detail,
            });
            transaction.query(
                "UPDATE system_audit_events SET seq = ?1, prev_hash = ?2, hash = ?3, actor_sealed = ?4 WHERE id = ?5",
            )
            .bind(seq)
            .bind(&previous)
            .bind(&hash)
            .bind(&actor)
            .bind(&id)
            .execute()
            .await?;
            previous = hash;
        }
        transaction.commit().await?;
        Ok(sealed)
    }

    /// Walks the chain from the oldest event that is kept and reports the first place it does not hold.
    pub async fn verify_audit_chain(&self) -> Result<AuditVerification> {
        self.seal_audit_events().await?;
        let rows: Vec<ChainRow> = self.db.read(
            "SELECT seq, prev_hash, hash, id, created_at, actor_user_id, actor_sealed, action, detail FROM system_audit_events ORDER BY seq ASC",
        )
        .fetch_all_as()
        .await?;
        let mut verification = AuditVerification {
            checked: rows.len() as i64,
            head: None,
            first_break: None,
        };
        let mut previous: Option<(i64, String)> = None;
        for (seq, prev_hash, hash, id, created_at, actor_now, actor_sealed, action, detail) in rows {
            let prev_hash = prev_hash.unwrap_or_default();
            let hash = hash.unwrap_or_default();
            let sealed_actor = actor_sealed.unwrap_or_default();
            let recomputed = event_hash(&SealedFields {
                seq,
                prev_hash: &prev_hash,
                id: &id,
                created_at: &created_at,
                actor: &sealed_actor,
                action: &action,
                detail: &detail,
            });
            // An account that was deleted clears actor_user_id; naming another account is a change.
            let actor_changed = actor_now.is_some_and(|actor| actor != sealed_actor);
            let reason = if recomputed != hash || actor_changed {
                Some("changed")
            } else if previous
                .as_ref()
                .is_some_and(|(last_seq, last_hash)| *last_seq + 1 != seq || *last_hash != prev_hash)
            {
                Some("missing_before")
            } else {
                None
            };
            if let Some(reason) = reason {
                verification.first_break = Some(AuditBreak {
                    id,
                    created_at,
                    reason: reason.to_owned(),
                });
                return Ok(verification);
            }
            verification.head = Some(hash.clone());
            previous = Some((seq, hash));
        }
        Ok(verification)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_changes_with_any_part_and_with_where_text_sits() {
        let base = SealedFields {
            seq: 1,
            prev_hash: "",
            id: "a",
            created_at: "t",
            actor: "u",
            action: "set",
            detail: "ab",
        };
        let first = event_hash(&base);
        assert_eq!(first.len(), 64);
        assert_ne!(first, event_hash(&SealedFields { detail: "ac", ..base }));
        assert_ne!(
            first,
            event_hash(&SealedFields {
                action: "seta",
                detail: "b",
                ..base
            })
        );
        assert_ne!(first, event_hash(&SealedFields { seq: 2, ..base }));
    }
}
