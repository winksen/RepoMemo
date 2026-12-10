use super::*;

impl StorageEngine {
    /// Keeps the hash of the secret the personal edition's app signs in with (V0.11.253), replacing an earlier one.
    pub async fn set_device_secret(&self, user_id: &str, secret_hash: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO local_device_secrets (user_id, secret_hash, created_at) VALUES (?1, ?2, ?3) \
             ON CONFLICT(user_id) DO UPDATE SET secret_hash = excluded.secret_hash, created_at = excluded.created_at",
        )
        .bind(user_id)
        .bind(secret_hash)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?;
        Ok(())
    }

    /// Whether the account asks for its password besides the device secret (V0.11.254).
    pub async fn device_lock(&self, user_id: &str) -> Result<bool> {
        Ok(
            sqlx::query_scalar::<_, i64>("SELECT password_lock FROM local_device_secrets WHERE user_id = ?1")
                .bind(user_id)
                .fetch_optional(self.reader())
                .await?
                .unwrap_or(0)
                != 0,
        )
    }

    /// Turns the lock on with a new password, or off. The two change together, so a lock never stands over a password
    /// nobody knows.
    pub async fn set_device_lock(&self, user_id: &str, password_hash: Option<&str>) -> Result<()> {
        let mut tx = self.db.writer().begin().await?;
        let changed = sqlx::query("UPDATE local_device_secrets SET password_lock = ?1 WHERE user_id = ?2")
            .bind(i64::from(password_hash.is_some()))
            .bind(user_id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if changed == 0 {
            repomemo_domain::bail_not_found!("This account does not sign in by the device.");
        }
        if let Some(hash) = password_hash {
            sqlx::query("UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(hash)
                .bind(Utc::now().to_rfc3339())
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The account a device secret signs in, found by the secret's hash.
    pub async fn device_secret_user(&self, secret_hash: &str) -> Result<Option<String>> {
        Ok(
            sqlx::query_scalar::<_, String>("SELECT user_id FROM local_device_secrets WHERE secret_hash = ?1")
                .bind(secret_hash)
                .fetch_optional(self.reader())
                .await?,
        )
    }
}
