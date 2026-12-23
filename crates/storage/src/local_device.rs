use super::*;

impl StorageEngine {
    /// Keeps the hash of the secret the personal edition's app signs in with (V0.11.253), replacing an earlier one.
    pub async fn set_device_secret(&self, user_id: &str, secret_hash: &str) -> Result<()> {
        self.db
            .write(
                "INSERT INTO local_device_secrets (user_id, secret_hash, created_at) VALUES (?1, ?2, ?3) \
             ON CONFLICT(user_id) DO UPDATE SET secret_hash = excluded.secret_hash, created_at = excluded.created_at",
            )
            .bind(user_id)
            .bind(secret_hash)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// Whether the account asks for its password besides the device secret (V0.11.254).
    pub async fn device_lock(&self, user_id: &str) -> Result<bool> {
        Ok(self
            .db
            .read("SELECT password_lock FROM local_device_secrets WHERE user_id = ?1")
            .bind(user_id)
            .scalar_optional::<bool>()
            .await?
            .unwrap_or(false))
    }

    /// Turns the lock on with a new password, or off. The two change together, so a lock never stands over a password
    /// nobody knows.
    pub async fn set_device_lock(&self, user_id: &str, password_hash: Option<&str>) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let changed = tx
            .query("UPDATE local_device_secrets SET password_lock = ?1 WHERE user_id = ?2")
            .bind(password_hash.is_some())
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("This account does not sign in by the device.");
        }
        if let Some(hash) = password_hash {
            tx.query("UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(hash)
                .bind(Utc::now().to_rfc3339())
                .bind(user_id)
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The account a device secret signs in, found by the secret's hash.
    pub async fn device_secret_user(&self, secret_hash: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT user_id FROM local_device_secrets WHERE secret_hash = ?1")
            .bind(secret_hash)
            .scalar_optional::<String>()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_device_secret_signs_in_one_account_until_it_is_replaced(storage) {
            let user = storage.create_user("me@example.com", "Me", "hash").await.unwrap();
            assert!(storage.set_device_lock(&user.id, Some("new")).await.is_err());
            assert!(!storage.device_lock(&user.id).await.unwrap());
            storage.set_device_secret(&user.id, "first").await.unwrap();
            storage.set_device_secret(&user.id, "second").await.unwrap();
            assert_eq!(storage.device_secret_user("first").await.unwrap(), None);
            assert_eq!(storage.device_secret_user("second").await.unwrap(), Some(user.id.clone()));
            storage.set_device_lock(&user.id, Some("new")).await.unwrap();
            assert!(storage.device_lock(&user.id).await.unwrap());
            let stored = storage.find_user_for_auth("me@example.com").await.unwrap().unwrap();
            assert_eq!(stored.password_hash, "new");
            storage.set_device_lock(&user.id, None).await.unwrap();
            assert!(!storage.device_lock(&user.id).await.unwrap());
        }
    }
}
