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
