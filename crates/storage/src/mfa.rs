//! Local multi-factor sign-in: the sealed TOTP secret, the replay guard and the single-use recovery codes.
use super::*;

impl StorageEngine {
    /// Whether the account has confirmed MFA, and how many recovery codes are still unused.
    pub async fn mfa_status(&self, user_id: &str) -> Result<(bool, i64)> {
        let enabled = self
            .db
            .read("SELECT enabled FROM user_mfa WHERE user_id = ?1")
            .bind(user_id)
            .scalar_optional::<i64>()
            .await?;
        let remaining: i64 = self
            .db
            .read("SELECT COUNT(*) FROM user_recovery_codes WHERE user_id = ?1 AND used_at IS NULL")
            .bind(user_id)
            .scalar()
            .await?;
        Ok((enabled == Some(1), remaining))
    }

    /// When the account was made and whether it has confirmed two-step sign-in (V0.11.33); `None` for an unknown account.
    pub async fn two_step_state(&self, user_id: &str) -> Result<Option<(String, bool)>> {
        let row = self
            .db
            .read("SELECT u.created_at, CAST(CASE WHEN EXISTS (SELECT 1 FROM user_mfa f WHERE f.user_id = u.id AND f.enabled = 1) THEN 1 ELSE 0 END AS BIGINT) FROM users u WHERE u.id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?;
        row.map(|row| Ok((row.get(0)?, row.get::<i64>(1)? != 0))).transpose()
    }

    /// Begins (or restarts) an enrollment with a new secret. An account that already has MFA must disable it first.
    pub async fn begin_mfa(&self, user_id: &str, secret: &str) -> Result<()> {
        let sealed = self.secrets.seal(secret, &format!("user_mfa:{user_id}"))?;
        let changed = self
            .db
            .write("INSERT INTO user_mfa (user_id, secret, enabled, last_step, created_at) VALUES (?1, ?2, 0, 0, ?3) ON CONFLICT(user_id) DO UPDATE SET secret = excluded.secret, last_step = 0, created_at = excluded.created_at WHERE user_mfa.enabled = 0")
            .bind(user_id)
            .bind(sealed)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_conflict!("Two-step sign-in is already on. Turn it off before setting it up again.");
        }
        Ok(())
    }

    /// The secret, whether it is confirmed and the newest accepted step.
    pub async fn mfa_secret(&self, user_id: &str) -> Result<Option<(String, bool, i64)>> {
        let row = self
            .db
            .read("SELECT secret, enabled, last_step FROM user_mfa WHERE user_id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?;
        row.map(|row| {
            let (sealed, enabled, step) = (row.get::<String>(0)?, row.get::<i64>(1)?, row.get::<i64>(2)?);
            Ok((
                self.secrets.open(&sealed, &format!("user_mfa:{user_id}"))?,
                enabled == 1,
                step,
            ))
        })
        .transpose()
    }

    /// Accepts a code's time step once: false when that step, or a later one, was already used.
    pub async fn accept_mfa_step(&self, user_id: &str, step: i64) -> Result<bool> {
        Ok(self
            .db
            .write("UPDATE user_mfa SET last_step = ?1 WHERE user_id = ?2 AND last_step < ?1")
            .bind(step)
            .bind(user_id)
            .execute()
            .await?
            == 1)
    }

    /// Turns MFA on after a first valid code, with these recovery code hashes. Returns false if there was no pending enrollment.
    pub async fn enable_mfa(&self, user_id: &str, step: i64, code_hashes: &[String]) -> Result<bool> {
        let mut tx = self.db.begin().await?;
        let changed = tx
            .query("UPDATE user_mfa SET enabled = 1, last_step = ?1, confirmed_at = ?2 WHERE user_id = ?3 AND enabled = 0 AND last_step < ?1")
            .bind(step)
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            return Ok(false);
        }
        replace_codes(&mut tx, user_id, code_hashes).await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Replaces every recovery code: the old ones, used or not, stop working.
    pub async fn replace_recovery_codes(&self, user_id: &str, code_hashes: &[String]) -> Result<()> {
        let mut tx = self.db.begin().await?;
        replace_codes(&mut tx, user_id, code_hashes).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Uses a recovery code: true once, false for an unknown or already used one.
    pub async fn use_recovery_code(&self, user_id: &str, code_hash: &str) -> Result<bool> {
        Ok(self
            .db
            .write(
                "UPDATE user_recovery_codes SET used_at = ?1 WHERE user_id = ?2 AND code_hash = ?3 AND used_at IS NULL",
            )
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .bind(code_hash)
            .execute()
            .await?
            == 1)
    }

    /// Removes MFA and its recovery codes. Returns whether the account had any.
    pub async fn disable_mfa(&self, user_id: &str) -> Result<bool> {
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM user_recovery_codes WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        let had = tx
            .query("DELETE FROM user_mfa WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?
            > 0;
        tx.commit().await?;
        Ok(had)
    }
}

async fn replace_codes(tx: &mut db::Tx, user_id: &str, hashes: &[String]) -> Result<()> {
    tx.query("DELETE FROM user_recovery_codes WHERE user_id = ?1")
        .bind(user_id)
        .execute()
        .await?;
    for hash in hashes {
        tx.query("INSERT INTO user_recovery_codes (user_id, code_hash) VALUES (?1, ?2)")
            .bind(user_id)
            .bind(hash)
            .execute()
            .await?;
    }
    Ok(())
}

/// The stored form of a recovery code: case and dashes do not matter.
pub fn recovery_code_hash(code: &str) -> String {
    let normalized: String = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    hash_refresh_token(&normalized)
}
