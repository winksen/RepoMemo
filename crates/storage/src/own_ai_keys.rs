//! A person's own keys for the providers of the model catalog (V0.13.66). A key is sealed for the person and the connection, no read
//! returns it, and it is dropped when the connection moves to another address: it is only ever sent where it was entered for.

use super::*;

fn own_key_context(user_id: &str, connection_id: &str) -> String {
    format!("own_ai_keys:{user_id}:{connection_id}")
}

impl StorageEngine {
    /// The connections a person has a key of their own for.
    pub async fn own_ai_key_connections(&self, user_id: &str) -> Result<Vec<String>> {
        Ok(self
            .db
            .read("SELECT connection_id FROM own_ai_keys WHERE user_id = ?1 ORDER BY connection_id")
            .bind(user_id)
            .fetch_all_as::<(String,)>()
            .await?
            .into_iter()
            .map(|(id,)| id)
            .collect())
    }

    pub async fn save_own_ai_key(&self, user_id: &str, connection_id: &str, key: &str) -> Result<()> {
        let key = key.trim();
        if key.is_empty() {
            repomemo_domain::bail_invalid!("Enter a key.");
        }
        self.get_cairn_connection(connection_id).await?;
        self.db
            .write(
                "INSERT INTO own_ai_keys (user_id, connection_id, api_key_sealed, created_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (user_id, connection_id) DO UPDATE SET api_key_sealed = excluded.api_key_sealed, created_at = excluded.created_at",
            )
            .bind(user_id)
            .bind(connection_id)
            .bind(self.secrets.seal(key, &own_key_context(user_id, connection_id))?)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    pub async fn delete_own_ai_key(&self, user_id: &str, connection_id: &str) -> Result<()> {
        self.db
            .write("DELETE FROM own_ai_keys WHERE user_id = ?1 AND connection_id = ?2")
            .bind(user_id)
            .bind(connection_id)
            .execute()
            .await?;
        Ok(())
    }

    /// The person's own key for a connection, for the server to ask the provider with.
    pub(crate) async fn own_ai_key(&self, user_id: &str, connection_id: &str) -> Result<Option<String>> {
        let sealed = self
            .db
            .read("SELECT api_key_sealed FROM own_ai_keys WHERE user_id = ?1 AND connection_id = ?2")
            .bind(user_id)
            .bind(connection_id)
            .scalar_optional::<String>()
            .await?;
        sealed
            .map(|sealed| self.secrets.open(&sealed, &own_key_context(user_id, connection_id)))
            .transpose()
    }

    /// The id a run reads its model by so that the person's own key is used; `None` when they have none for it. Every path that reads
    /// a provider by its id then asks with that key.
    pub async fn provider_id_with_own_key(&self, provider: &ProviderSettings, user_id: &str) -> Result<Option<String>> {
        let (Some(workspace_id), Some(model_id)) = (
            provider.workspace_id.as_deref(),
            provider.metadata.get("cairn_model_id").and_then(Value::as_str),
        ) else {
            return Ok(None);
        };
        let connection = self.get_cairn_model(model_id).await?.connection_id;
        Ok(self
            .own_ai_key(user_id, &connection)
            .await?
            .map(|_| crate::cairn_resolution::own_key_provider_id(workspace_id, model_id, user_id)))
    }
}
