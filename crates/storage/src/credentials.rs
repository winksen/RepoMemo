//! Credentials of remote repository links (roadmap S6a, V0.2.19).
//!
//! A credential is a read-only token (`https`) or a deploy key (`ssh`). It is
//! sealed with the same key as AI provider keys, bound to its link, and only
//! the sync engine ever opens it: nothing in the API returns it, and
//! [`RepoSecret`] cannot be printed by accident.

use super::*;
use repomemo_domain::WebhookDelivery;

/// What can be said about a stored credential without opening it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoCredentialInfo {
    /// `token` or `deploy_key`.
    pub kind: String,
    /// The account name that goes with a token, if one was given.
    pub username: Option<String>,
    pub updated_at: String,
}

/// Most calls kept for one source.
const MAX_DELIVERIES_KEPT: i64 = 100;

/// An opened credential, for handing to git and nothing else. `Debug` hides
/// the secret, and there is no `Serialize`.
#[derive(Clone)]
pub struct RepoSecret {
    pub kind: String,
    pub username: Option<String>,
    secret: String,
}

impl RepoSecret {
    /// The secret itself. Call only to pass it to the process that needs it.
    pub fn expose(&self) -> &str {
        &self.secret
    }
}

impl std::fmt::Debug for RepoSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RepoSecret")
            .field("kind", &self.kind)
            .field("username", &self.username)
            .field("secret", &"<hidden>")
            .finish()
    }
}

/// The longest secret kept: a deploy key is a few KiB at most.
const MAX_SECRET_BYTES: usize = 16 * 1024;

fn credential_context(source_id: &str) -> String {
    format!("repo_credentials:{source_id}:secret")
}

fn webhook_context(source_id: &str) -> String {
    format!("repo_webhooks:{source_id}:secret")
}

/// What can be said about a repository's webhook without its secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoWebhookInfo {
    pub created_at: String,
    pub last_received_at: Option<String>,
}

impl StorageEngine {
    /// Saves (or replaces) the credential of a repository link.
    pub async fn set_repo_credential(
        &self,
        source_id: &str,
        kind: &str,
        username: Option<&str>,
        secret: &str,
        actor_user_id: Option<&str>,
    ) -> Result<RepoCredentialInfo> {
        if !matches!(kind, "token" | "deploy_key") {
            repomemo_domain::bail_invalid!("A credential is a token or a deploy key.");
        }
        let secret = secret.trim();
        if secret.is_empty() {
            repomemo_domain::bail_invalid!("Enter the token or key.");
        }
        if secret.len() > MAX_SECRET_BYTES {
            repomemo_domain::bail_invalid!("That token or key is too long.");
        }
        if kind == "token" && secret.chars().any(|c| c.is_control() || c.is_whitespace()) {
            repomemo_domain::bail_invalid!("A token has no spaces or line breaks.");
        }
        if kind == "deploy_key" && !secret.starts_with("-----BEGIN ") {
            repomemo_domain::bail_invalid!(
                "A deploy key is a private key in PEM or OpenSSH form (it starts with -----BEGIN)."
            );
        }
        let username = username.map(str::trim).filter(|name| !name.is_empty());
        if let Some(name) = username {
            if name.len() > 100
                || name
                    .chars()
                    .any(|c| c.is_control() || c.is_whitespace() || c == ':' || c == '@')
            {
                repomemo_domain::bail_invalid!("That account name is not valid.");
            }
        }
        let is_repository = self
            .db
            .read("SELECT COUNT(*) FROM sources WHERE id = ?1 AND type IN ('git_repo', 'connector')")
            .bind(source_id)
            .scalar::<i64>()
            .await?;
        if is_repository == 0 {
            repomemo_domain::bail_not_found!("Repository was not found.");
        }
        let sealed = self.secrets.seal(secret, &credential_context(source_id))?;
        let now = Utc::now().to_rfc3339();
        self.db.write(r#"INSERT INTO repo_credentials (source_id, kind, username, sealed_secret, created_by_user_id, created_at, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
               ON CONFLICT(source_id) DO UPDATE SET kind = excluded.kind, username = excluded.username,
                 sealed_secret = excluded.sealed_secret, created_by_user_id = excluded.created_by_user_id,
                 updated_at = excluded.updated_at"#,)
.bind(source_id)
.bind(kind)
.bind(username)
.bind(sealed)
.bind(actor_user_id)
.bind(&now)
.execute()
        .await?;
        Ok(RepoCredentialInfo {
            kind: kind.to_owned(),
            username: username.map(str::to_owned),
            updated_at: now,
        })
    }

    /// What is stored for a link, without the secret.
    pub async fn repo_credential_info(&self, source_id: &str) -> Result<Option<RepoCredentialInfo>> {
        let row = self
            .db
            .read("SELECT kind, username, updated_at FROM repo_credentials WHERE source_id = ?1")
            .bind(source_id)
            .fetch_optional_as::<(String, Option<String>, String)>()
            .await?;
        Ok(row.map(|(kind, username, updated_at)| RepoCredentialInfo {
            kind,
            username,
            updated_at,
        }))
    }

    /// Opens the credential of a link, for the sync engine to hand to git. A
    /// credential that no longer opens (the secret key changed) is reported in
    /// the log without its value and treated as missing, so it can be entered
    /// again.
    pub async fn open_repo_credential(&self, source_id: &str) -> Result<Option<RepoSecret>> {
        let row = self
            .db
            .read("SELECT kind, username, sealed_secret FROM repo_credentials WHERE source_id = ?1")
            .bind(source_id)
            .fetch_optional_as::<(String, Option<String>, String)>()
            .await?;
        let Some((kind, username, sealed)) = row else {
            return Ok(None);
        };
        match self.secrets.open(&sealed, &credential_context(source_id)) {
            Ok(secret) => Ok(Some(RepoSecret { kind, username, secret })),
            Err(error) => {
                tracing::warn!(repository = %source_id, error = %error, "A repository credential could not be decrypted");
                Ok(None)
            }
        }
    }

    /// Makes (or replaces) the secret that signs a repository's push
    /// webhooks and returns it. This is the only time it is shown.
    pub async fn create_repo_webhook(&self, source_id: &str, actor_user_id: Option<&str>) -> Result<String> {
        use ring::rand::{SecureRandom, SystemRandom};
        let exists = self
            .db
            .read("SELECT COUNT(*) FROM sources WHERE id = ?1 AND type IN ('git_repo', 'connector')")
            .bind(source_id)
            .scalar::<i64>()
            .await?;
        if exists == 0 {
            repomemo_domain::bail_not_found!("Repository was not found.");
        }
        let mut bytes = [0_u8; 32];
        SystemRandom::new()
            .fill(&mut bytes)
            .map_err(|_| anyhow::anyhow!("a webhook secret could not be generated"))?;
        let secret = hex::encode(bytes);
        let sealed = self.secrets.seal(&secret, &webhook_context(source_id))?;
        self.db.write(r#"INSERT INTO repo_webhooks (source_id, sealed_secret, created_by_user_id, created_at, last_received_at)
               VALUES (?1, ?2, ?3, ?4, NULL)
               ON CONFLICT(source_id) DO UPDATE SET sealed_secret = excluded.sealed_secret,
                 created_by_user_id = excluded.created_by_user_id, created_at = excluded.created_at,
                 last_received_at = NULL"#,)
.bind(source_id)
.bind(sealed)
.bind(actor_user_id)
.bind(Utc::now().to_rfc3339())
.execute()
        .await?;
        Ok(secret)
    }

    /// The secret to check a webhook's signature with.
    pub async fn open_repo_webhook_secret(&self, source_id: &str) -> Result<Option<String>> {
        let sealed = self
            .db
            .read("SELECT sealed_secret FROM repo_webhooks WHERE source_id = ?1")
            .bind(source_id)
            .scalar_optional::<String>()
            .await?;
        Ok(match sealed {
            Some(sealed) => match self.secrets.open(&sealed, &webhook_context(source_id)) {
                Ok(secret) => Some(secret),
                Err(error) => {
                    tracing::warn!(repository = %source_id, error = %error, "A webhook secret could not be decrypted");
                    None
                }
            },
            None => None,
        })
    }

    pub async fn repo_webhook_info(&self, source_id: &str) -> Result<Option<RepoWebhookInfo>> {
        let row = self
            .db
            .read("SELECT created_at, last_received_at FROM repo_webhooks WHERE source_id = ?1")
            .bind(source_id)
            .fetch_optional_as::<(String, Option<String>)>()
            .await?;
        Ok(row.map(|(created_at, last_received_at)| RepoWebhookInfo {
            created_at,
            last_received_at,
        }))
    }

    /// Notes that a correctly signed call arrived.
    pub async fn touch_repo_webhook(&self, source_id: &str) -> Result<()> {
        self.db
            .write("UPDATE repo_webhooks SET last_received_at = ?1 WHERE source_id = ?2")
            .bind(Utc::now().to_rfc3339())
            .bind(source_id)
            .execute()
            .await?;
        Ok(())
    }

    /// Notes a call a source's webhook received and what became of it; keeps the newest hundred for the source.
    /// Returns the id of the row.
    pub async fn record_webhook_delivery(
        &self,
        source_id: &str,
        sender: &str,
        event: &str,
        delivery_id: &str,
        outcome: &str,
        reason: &str,
    ) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let clip = |text: &str, max: usize| text.chars().take(max).collect::<String>();
        self.db.write(r#"INSERT INTO webhook_deliveries (id, source_id, received_at, sender, event, delivery_id, outcome, reason)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,)
.bind(&id)
.bind(source_id)
.bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
.bind(clip(sender, 16))
.bind(clip(event, 80))
.bind(clip(delivery_id, 128))
.bind(clip(outcome, 16))
.bind(clip(reason, 400))
.execute()
        .await?;
        let tie = dialect::tiebreak(self.db.backend(), "id");
        self.db
            .write(format!(
                r#"DELETE FROM webhook_deliveries WHERE source_id = ?1 AND id NOT IN
                 (SELECT id FROM webhook_deliveries WHERE source_id = ?1
                  ORDER BY received_at DESC, {tie} DESC LIMIT ?2)"#
            ))
            .bind(source_id)
            .bind(MAX_DELIVERIES_KEPT)
            .execute()
            .await?;
        Ok(id)
    }

    /// `id, received_at, sender, event, delivery_id, outcome, reason, resent_at`, by position.
    fn webhook_delivery_row(row: &db::DbRow) -> Result<WebhookDelivery, sqlx::Error> {
        Ok(WebhookDelivery {
            id: row.get(0)?,
            received_at: row.get(1)?,
            sender: row.get(2)?,
            event: row.get(3)?,
            delivery_id: row.get(4)?,
            outcome: row.get(5)?,
            reason: row.get(6)?,
            resent_at: row.get(7)?,
        })
    }

    /// The calls a source's webhook received, newest first.
    pub async fn list_webhook_deliveries(&self, source_id: &str, limit: i64) -> Result<Vec<WebhookDelivery>> {
        let tie = dialect::tiebreak(self.db.backend(), "id");
        let rows = self
            .db
            .read(format!(
                r#"SELECT id, received_at, sender, event, delivery_id, outcome, reason, resent_at
               FROM webhook_deliveries WHERE source_id = ?1
               ORDER BY received_at DESC, {tie} DESC LIMIT ?2"#
            ))
            .bind(source_id)
            .bind(limit)
            .fetch_all()
            .await?;
        Ok(rows.iter().map(Self::webhook_delivery_row).collect::<Result<_, _>>()?)
    }

    /// One call of a source, if it has it.
    pub async fn webhook_delivery(&self, source_id: &str, id: &str) -> Result<Option<WebhookDelivery>> {
        let row = self
            .db
            .read(
                r#"SELECT id, received_at, sender, event, delivery_id, outcome, reason, resent_at
               FROM webhook_deliveries WHERE source_id = ?1 AND id = ?2"#,
            )
            .bind(source_id)
            .bind(id)
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(Self::webhook_delivery_row).transpose()?)
    }

    /// Notes that a call was sent again, and by whom.
    pub async fn mark_webhook_delivery_resent(&self, source_id: &str, id: &str, user_id: &str) -> Result<()> {
        self.db
            .write(
                "UPDATE webhook_deliveries SET resent_at = ?1, resent_by_user_id = ?2 WHERE source_id = ?3 AND id = ?4",
            )
            .bind(Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
            .bind(user_id)
            .bind(source_id)
            .bind(id)
            .execute()
            .await?;
        Ok(())
    }

    /// Removes a repository's webhook secret. Returns whether there was one.
    pub async fn clear_repo_webhook(&self, source_id: &str) -> Result<bool> {
        Ok(self
            .db
            .write("DELETE FROM repo_webhooks WHERE source_id = ?1")
            .bind(source_id)
            .execute()
            .await?
            > 0)
    }

    /// Removes a link's credential. Returns whether there was one.
    pub async fn clear_repo_credential(&self, source_id: &str) -> Result<bool> {
        Ok(self
            .db
            .write("DELETE FROM repo_credentials WHERE source_id = ?1")
            .bind(source_id)
            .execute()
            .await?
            > 0)
    }
}

#[cfg(test)]
mod tests {

    crate::tests_postgres::on_both! {
    #[ignore = "needs organizations and workspaces (V0.11.171)"]
            async fn a_credential_is_sealed_never_shown_and_dies_with_its_link(storage) {
                let owner = storage.create_user("cred@example.com", "Cred", "hash").await.unwrap();
                let organization = storage.create_organization(&owner.id, "Team").await.unwrap();
                let workspace = storage
                    .create_shared_workspace(&owner.id, &organization.id, "Ledger")
                    .await
                    .unwrap();
                let source_id = uuid::Uuid::new_v4().to_string();
                storage.db.write("INSERT INTO sources (id, workspace_id, type, name, root_uri, created_at, updated_at) VALUES (?1, ?2, 'git_repo', 'app', 'https://github.com/acme/app', 'now', 'now')")
    .bind(&source_id)
    .bind(&workspace.workspace.id)
    .execute()
                    .await
                    .unwrap();

                assert!(storage
                    .set_repo_credential(&source_id, "token", None, "  ", None)
                    .await
                    .is_err());
                assert!(storage
                    .set_repo_credential(&source_id, "token", None, "has a space", None)
                    .await
                    .is_err());
                assert!(storage
                    .set_repo_credential(&source_id, "deploy_key", None, "not a key", None)
                    .await
                    .is_err());
                assert!(storage
                    .set_repo_credential("missing", "token", None, "ghp_secretvalue", None)
                    .await
                    .is_err());

                let info = storage
                    .set_repo_credential(
                        &source_id,
                        "token",
                        Some("x-access-token"),
                        "ghp_secretvalue",
                        Some(&owner.id),
                    )
                    .await
                    .unwrap();
                assert_eq!(
                    (info.kind.as_str(), info.username.as_deref()),
                    ("token", Some("x-access-token"))
                );
                let stored: String = storage.db.write("SELECT sealed_secret FROM repo_credentials WHERE source_id = ?1")
    .bind(&source_id)
    .scalar()
                    .await
                    .unwrap();
                assert!(!stored.contains("ghp_secretvalue"), "the secret is stored sealed");
                let opened = storage.open_repo_credential(&source_id).await.unwrap().unwrap();
                assert_eq!(opened.expose(), "ghp_secretvalue");
                assert!(
                    !format!("{opened:?}").contains("ghp_secretvalue"),
                    "it cannot be printed by accident"
                );
                assert_eq!(
                    storage.repo_credential_info(&source_id).await.unwrap().unwrap().kind,
                    "token"
                );

                // A sealed value copied onto another link does not open there.
                let other_id = uuid::Uuid::new_v4().to_string();
                storage.db.write("INSERT INTO sources (id, workspace_id, type, name, root_uri, created_at, updated_at) VALUES (?1, ?2, 'git_repo', 'other', 'https://github.com/acme/other', 'now', 'now')")
    .bind(&other_id)
    .bind(&workspace.workspace.id)
    .execute()
                    .await
                    .unwrap();
                storage.db.write("INSERT INTO repo_credentials (source_id, kind, username, sealed_secret, created_at, updated_at) VALUES (?1, 'token', NULL, ?2, 'now', 'now')")
    .bind(&other_id)
    .bind(&stored)
    .execute()
                    .await
                    .unwrap();
                assert!(storage.open_repo_credential(&other_id).await.unwrap().is_none());

                assert!(storage.clear_repo_credential(&source_id).await.unwrap());
                assert!(storage.open_repo_credential(&source_id).await.unwrap().is_none());

                // A webhook secret is made once, stored sealed, and dies with its link.
                assert!(storage.create_repo_webhook("missing", None).await.is_err());
                let secret = storage.create_repo_webhook(&source_id, Some(&owner.id)).await.unwrap();
                assert_eq!(secret.len(), 64);
                let stored: String = storage.db.write("SELECT sealed_secret FROM repo_webhooks WHERE source_id = ?1")
    .bind(&source_id)
    .scalar()
                    .await
                    .unwrap();
                assert!(!stored.contains(&secret));
                assert_eq!(
                    storage.open_repo_webhook_secret(&source_id).await.unwrap().as_deref(),
                    Some(secret.as_str())
                );
                assert!(storage
                    .repo_webhook_info(&source_id)
                    .await
                    .unwrap()
                    .unwrap()
                    .last_received_at
                    .is_none());
                storage.touch_repo_webhook(&source_id).await.unwrap();
                assert!(storage
                    .repo_webhook_info(&source_id)
                    .await
                    .unwrap()
                    .unwrap()
                    .last_received_at
                    .is_some());
                let renewed = storage.create_repo_webhook(&source_id, None).await.unwrap();
                assert_ne!(renewed, secret);
                assert!(storage
                    .repo_webhook_info(&source_id)
                    .await
                    .unwrap()
                    .unwrap()
                    .last_received_at
                    .is_none());
                assert!(storage.clear_repo_webhook(&source_id).await.unwrap());
                assert!(storage.open_repo_webhook_secret(&source_id).await.unwrap().is_none());
            }
        }
}
