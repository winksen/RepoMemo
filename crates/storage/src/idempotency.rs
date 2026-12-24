//! What a request with an `Idempotency-Key` was answered (V0.12.160), so that sending it again makes nothing twice.

use crate::*;

/// How long the first answer is given again.
const KEPT_HOURS: i64 = 24;
/// A request that has not ended after this was cut off by a stop of the server; the key may be used again.
const ABANDONED_HOURS: i64 = 1;

/// What the store says of a key.
#[derive(Debug, PartialEq, Eq)]
pub enum IdempotencyClaim {
    /// Nobody used it: the request goes on, and [`StorageEngine::finish_idempotent`] or
    /// [`StorageEngine::release_idempotent`] ends it.
    New,
    /// The first request still runs.
    Running,
    /// It was used for another request.
    OtherRequest,
    Done {
        status: u16,
        answer: String,
    },
}

impl StorageEngine {
    /// Takes a key for a request, or says what became of the first one that did.
    pub async fn claim_idempotency_key(
        &self,
        key_hash: &str,
        user_id: &str,
        request_hash: &str,
    ) -> Result<IdempotencyClaim> {
        let now = Utc::now();
        let since = |hours: i64| (now - chrono::Duration::hours(hours)).to_rfc3339();
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM idempotency_keys WHERE key_hash = ?1 AND (created_at < ?2 OR (status IS NULL AND created_at < ?3))")
            .bind(key_hash)
            .bind(since(KEPT_HOURS))
            .bind(since(ABANDONED_HOURS))
            .execute()
            .await?;
        let taken = tx
            .query("INSERT INTO idempotency_keys (key_hash, user_id, request_hash, created_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING")
            .bind(key_hash)
            .bind(user_id)
            .bind(request_hash)
            .bind(now.to_rfc3339())
            .execute()
            .await?;
        tx.commit().await?;
        if taken == 1 {
            return Ok(IdempotencyClaim::New);
        }
        let first = self
            .db
            .read("SELECT request_hash, status, answer FROM idempotency_keys WHERE key_hash = ?1")
            .bind(key_hash)
            .fetch_optional_as::<(String, Option<i64>, String)>()
            .await?;
        Ok(match first {
            Some((first, _, _)) if first != request_hash => IdempotencyClaim::OtherRequest,
            Some((_, Some(status), answer)) => IdempotencyClaim::Done {
                status: u16::try_from(status)?,
                answer,
            },
            // Gone between the two: the first request failed just now, and the caller asks again.
            _ => IdempotencyClaim::Running,
        })
    }

    /// Keeps the answer for a repeat.
    pub async fn finish_idempotent(&self, key_hash: &str, status: u16, answer: &str) -> Result<()> {
        self.db
            .write("UPDATE idempotency_keys SET status = ?2, answer = ?3 WHERE key_hash = ?1")
            .bind(key_hash)
            .bind(i64::from(status))
            .bind(answer)
            .execute()
            .await?;
        Ok(())
    }

    /// Frees the key of a request that was refused or failed, so it can be sent again.
    pub async fn release_idempotent(&self, key_hash: &str) -> Result<()> {
        self.db
            .write("DELETE FROM idempotency_keys WHERE key_hash = ?1 AND status IS NULL")
            .bind(key_hash)
            .execute()
            .await?;
        Ok(())
    }

    /// Forgets the answers whose day has passed.
    pub async fn purge_idempotency_keys(&self) -> Result<u64> {
        Ok(self
            .db
            .write("DELETE FROM idempotency_keys WHERE created_at < ?1")
            .bind((Utc::now() - chrono::Duration::hours(KEPT_HOURS)).to_rfc3339())
            .execute()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_repeat_gets_the_first_answer_until_its_day_has_passed(storage) {
            let (user, _, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let claim = |request: &'static str| storage.claim_idempotency_key("key", &user, request);
            assert_eq!(claim("a").await.unwrap(), IdempotencyClaim::New);
            assert_eq!(claim("a").await.unwrap(), IdempotencyClaim::Running);
            // A refused request frees the key.
            storage.release_idempotent("key").await.unwrap();
            assert_eq!(claim("a").await.unwrap(), IdempotencyClaim::New);
            storage.finish_idempotent("key", 201, "{}").await.unwrap();
            storage.release_idempotent("key").await.unwrap();
            let done = IdempotencyClaim::Done { status: 201, answer: "{}".to_owned() };
            assert_eq!(claim("a").await.unwrap(), done);
            assert_eq!(claim("b").await.unwrap(), IdempotencyClaim::OtherRequest);
            assert_eq!(storage.purge_idempotency_keys().await.unwrap(), 0);
            storage.db.write("UPDATE idempotency_keys SET created_at = '2020-01-01'").execute().await.unwrap();
            assert_eq!(claim("b").await.unwrap(), IdempotencyClaim::New);
            storage.db.write("UPDATE idempotency_keys SET created_at = '2020-01-01'").execute().await.unwrap();
            assert_eq!(storage.purge_idempotency_keys().await.unwrap(), 1);
        }
    }
}
