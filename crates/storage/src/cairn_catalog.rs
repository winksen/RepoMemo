//! The model catalog (V0.9.75): connections to model servers and the models they offer, kept once for the whole server. A
//! connection holds the address and the encrypted key; a model holds what CAIRN needs to choose it. Every change is checked against
//! the version the caller read, so two administrators cannot overwrite each other unseen. The key is write-only: no read returns it.

use serde::Serialize;
use serde_json::Value;

use super::*;

/// The connection kinds the catalog holds, as providers name them.
pub const CONNECTION_KINDS: &[&str] = &["ollama", "openrouter", "openai_compatible"];
/// What a model is for.
pub const MODEL_PURPOSES: &[&str] = &["text", "vision", "embedding"];
/// How a model takes tools, as the model traits name them.
pub const TOOL_MODES: &[&str] = &["none", "json", "native"];
/// The highest price that can be set, in millionths of a dollar for a million tokens.
const MAX_PRICE: i64 = 10_000_000_000;
/// The longest name of a connection or a model.
pub const CATALOG_NAME_CHARS: usize = 80;

/// A connection to a model server. The key is never part of it, only whether there is one.
#[derive(Debug, Clone, Serialize)]
pub struct CairnConnection {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    pub has_key: bool,
    /// The workspace of a key made for a whole organization (V0.13.27); not a secret.
    pub key_workspace: Option<String>,
    /// The day its key ends, as `YYYY-MM-DD` (V0.13.67).
    pub key_ends_on: Option<String>,
    /// `local` or `cloud`: where the model server runs, so what may be sent to it.
    pub locality: String,
    pub enabled: bool,
    pub cloud_acknowledged_at: Option<String>,
    pub cloud_acknowledged_by: Option<String>,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
    pub updated_by: Option<String>,
}

/// A connection to make.
pub struct NewCairnConnection {
    pub key_workspace: Option<String>,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub locality: String,
    pub enabled: bool,
}

/// What an edit of a connection sets. `api_key` is `None` to keep the stored key, which is kept only while the connection keeps
/// pointing at the same kind and address; an empty text removes it.
pub struct CairnConnectionChange {
    /// `None` keeps what is stored, an empty text removes it.
    pub key_workspace: Option<String>,
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub locality: String,
    pub enabled: bool,
}

/// What a model costs (V0.13.77), in millionths of a US dollar for a million tokens; none where it is not known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct ModelPrices {
    pub input: Option<i64>,
    pub output: Option<i64>,
    /// A token the provider still had from before; none is the price of any other.
    pub cached: Option<i64>,
}

impl ModelPrices {
    /// The price of a call in millionths of a dollar: `cached` is the part of `input` that was reused. Unknown without both prices.
    pub fn cost(self, input: i64, cached: i64, output: i64) -> Option<i64> {
        let (read, written) = (self.input?, self.output?);
        let cached = cached.clamp(0, input.max(0));
        let of = |tokens: i64, price: i64| i128::from(tokens) * i128::from(price);
        let total = of(input - cached, read) + of(cached, self.cached.unwrap_or(read)) + of(output, written);
        i64::try_from(total / 1_000_000).ok()
    }
}

/// A model of a connection.
#[derive(Debug, Clone, Serialize)]
pub struct CairnModel {
    pub prices: ModelPrices,
    pub id: String,
    pub connection_id: String,
    /// The name the model server knows it by.
    pub model_id: String,
    pub display_name: String,
    pub purpose: String,
    pub tool_mode: String,
    pub context_tokens: i64,
    pub vision: bool,
    /// The newest live evaluation report attached to the model, if any.
    pub evaluation: Option<Value>,
    pub fallback_model_id: Option<String>,
    /// The roles allowed to use the model; `None` leaves it to everyone who may use AI.
    pub roles: Option<Vec<String>>,
    pub enabled: bool,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
    pub updated_by: Option<String>,
}

/// A model to add.
pub struct NewCairnModel {
    pub connection_id: String,
    pub model_id: String,
    pub display_name: String,
    pub purpose: String,
    pub tool_mode: String,
    pub context_tokens: i64,
    pub vision: bool,
    pub evaluation: Option<Value>,
    pub fallback_model_id: Option<String>,
    pub roles: Option<Vec<String>>,
    pub enabled: bool,
}

/// What an edit of a model sets: everything but where it comes from.
pub struct CairnModelChange {
    pub display_name: String,
    pub tool_mode: String,
    pub context_tokens: i64,
    pub vision: bool,
    pub evaluation: Option<Value>,
    pub fallback_model_id: Option<String>,
    pub roles: Option<Vec<String>>,
    pub enabled: bool,
}

/// The outcome of a change checked against a version: saved, or the current state when someone else changed it first.
#[derive(Debug)]
pub enum CairnSaved<T> {
    Saved(T),
    Stale(T),
}

impl CairnConnection {
    /// Whether the connection's models may be chosen: it is on, and one that leaves the network has the confirmation (V0.9.81).
    pub fn is_usable(&self) -> bool {
        self.enabled && (self.locality == "local" || self.cloud_acknowledged_at.is_some())
    }
}

fn connection_secret_context(connection_id: &str) -> String {
    format!("cairn_connections:{connection_id}:api_key")
}

fn connection_from(row: &db::DbRow) -> Result<CairnConnection, sqlx::Error> {
    Ok(CairnConnection {
        id: row.get("id")?,
        kind: row.get("kind")?,
        name: row.get("name")?,
        base_url: row.get("base_url")?,
        has_key: row.get::<Option<String>>("api_key_sealed")?.is_some(),
        key_workspace: row.get("key_workspace")?,
        key_ends_on: row.get("key_ends_on")?,
        locality: row.get("locality")?,
        enabled: row.get::<i64>("enabled")? != 0,
        cloud_acknowledged_at: row.get("cloud_acknowledged_at")?,
        cloud_acknowledged_by: row.get("cloud_acknowledged_by")?,
        version: row.get("version")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        updated_by: row.get("updated_by")?,
    })
}

fn model_from(row: &db::DbRow) -> Result<CairnModel, sqlx::Error> {
    Ok(CairnModel {
        prices: ModelPrices {
            input: row.get("price_input")?,
            output: row.get("price_output")?,
            cached: row.get("price_cached")?,
        },
        id: row.get("id")?,
        connection_id: row.get("connection_id")?,
        model_id: row.get("model_id")?,
        display_name: row.get("display_name")?,
        purpose: row.get("purpose")?,
        tool_mode: row.get("tool_mode")?,
        context_tokens: row.get("context_tokens")?,
        vision: row.get::<i64>("vision")? != 0,
        evaluation: row
            .get::<Option<String>>("evaluation_json")?
            .and_then(|text| serde_json::from_str(&text).ok()),
        fallback_model_id: row.get("fallback_model_id")?,
        roles: row
            .get::<Option<String>>("roles_json")?
            .and_then(|text| serde_json::from_str(&text).ok()),
        enabled: row.get::<i64>("enabled")? != 0,
        version: row.get("version")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        updated_by: row.get("updated_by")?,
    })
}

fn checked_name(name: &str, what: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        repomemo_domain::bail_invalid!("A {what} needs a name.");
    }
    if name.chars().count() > CATALOG_NAME_CHARS {
        repomemo_domain::bail_invalid!("A {what}'s name is at most {CATALOG_NAME_CHARS} characters.");
    }
    Ok(name.to_owned())
}

fn checked_choice(value: &str, allowed: &[&str], what: &str) -> Result<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        repomemo_domain::bail_invalid!("{value} is not a {what}; use {}.", allowed.join(", "))
    }
}

/// It is sent as a header, so it holds nothing a header cannot.
fn checked_key_workspace(workspace: Option<&str>) -> Result<Option<String>> {
    let Some(workspace) = workspace.map(str::trim).filter(|workspace| !workspace.is_empty()) else {
        return Ok(None);
    };
    if workspace.len() > 100
        || !workspace
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        repomemo_domain::bail_invalid!("A workspace ID has only letters, digits, - and _, such as wrkspc_01AbCd.");
    }
    Ok(Some(workspace.to_owned()))
}

fn checked_base_url(base_url: &str) -> Result<String> {
    let base_url = base_url.trim().trim_end_matches('/').to_owned();
    if base_url.is_empty() {
        repomemo_domain::bail_invalid!("A connection needs an address.");
    }
    Ok(base_url)
}

fn roles_json(roles: &Option<Vec<String>>) -> Result<Option<String>> {
    match roles {
        None => Ok(None),
        Some(roles) => {
            for role in roles {
                checked_choice(role, &["owner", "admin", "member", "viewer"], "role")?;
            }
            Ok(Some(serde_json::to_string(roles)?))
        }
    }
}

impl StorageEngine {
    /// Every connection, by name.
    pub async fn list_cairn_connections(&self) -> Result<Vec<CairnConnection>> {
        let rows = self
            .db
            .read(format!(
                "SELECT * FROM cairn_connections ORDER BY {} ASC, id ASC",
                dialect::ci(self.db.backend(), "name")
            ))
            .fetch_all()
            .await?;
        Ok(rows.iter().map(connection_from).collect::<Result<_, _>>()?)
    }

    pub async fn get_cairn_connection(&self, id: &str) -> Result<CairnConnection> {
        let row = self
            .db
            .read("SELECT * FROM cairn_connections WHERE id = ?1")
            .bind(id)
            .fetch_optional()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("The connection was not found."))?;
        Ok(connection_from(&row)?)
    }

    /// The key of a connection, for the server to call the model server with. It is never part of a read the caller serializes.
    pub async fn cairn_connection_key(&self, id: &str) -> Result<Option<String>> {
        let sealed = self
            .db
            .read("SELECT api_key_sealed FROM cairn_connections WHERE id = ?1")
            .bind(id)
            .scalar_optional::<Option<String>>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("The connection was not found."))?;
        sealed
            .map(|sealed| self.secrets.open(&sealed, &connection_secret_context(id)))
            .transpose()
    }

    pub async fn create_cairn_connection(&self, new: NewCairnConnection, actor: &str) -> Result<CairnConnection> {
        self.insert_cairn_connection(new, Some(actor), false).await
    }

    /// A connection made by the server itself, from what a workspace's provider held (V0.9.78): no person made it, and it may carry
    /// the acknowledgement the workspace's provider already had.
    pub async fn import_cairn_connection(
        &self,
        new: NewCairnConnection,
        acknowledged: bool,
    ) -> Result<CairnConnection> {
        self.insert_cairn_connection(new, None, acknowledged).await
    }

    async fn insert_cairn_connection(
        &self,
        new: NewCairnConnection,
        actor: Option<&str>,
        acknowledged: bool,
    ) -> Result<CairnConnection> {
        checked_choice(&new.kind, CONNECTION_KINDS, "kind of connection")?;
        checked_choice(&new.locality, &["local", "cloud"], "locality")?;
        let name = checked_name(&new.name, "connection")?;
        let base_url = checked_base_url(&new.base_url)?;
        let key_workspace = checked_key_workspace(new.key_workspace.as_deref())?;
        let id = Uuid::new_v4().to_string();
        let sealed = match new.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
            Some(key) => Some(self.secrets.seal(key, &connection_secret_context(&id))?),
            None => None,
        };
        let now = Utc::now().to_rfc3339();
        self.db.write(
            "INSERT INTO cairn_connections (id, kind, name, base_url, api_key_sealed, locality, enabled, created_at, updated_at, updated_by,
               cloud_acknowledged_at, key_workspace)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10, ?11)",
        )
        .bind(&id)
        .bind(&new.kind)
        .bind(name)
        .bind(base_url)
        .bind(sealed)
        .bind(&new.locality)
        .bind(new.enabled)
        .bind(&now)
        .bind(actor)
        .bind(acknowledged.then(|| now.clone()))
        .bind(key_workspace)
        .execute()
        .await?;
        self.get_cairn_connection(&id).await
    }

    /// Edits a connection that was read at `expected_version`. The key is kept only while the address does not change, so changing
    /// where requests go cannot send the stored key to a new address.
    pub async fn update_cairn_connection(
        &self,
        id: &str,
        expected_version: i64,
        change: CairnConnectionChange,
        actor: &str,
    ) -> Result<CairnSaved<CairnConnection>> {
        checked_choice(&change.locality, &["local", "cloud"], "locality")?;
        let name = checked_name(&change.name, "connection")?;
        let base_url = checked_base_url(&change.base_url)?;
        let existing = self.get_cairn_connection(id).await?;
        if existing.version != expected_version {
            return Ok(CairnSaved::Stale(existing));
        }
        let key_workspace = match change.key_workspace.as_deref() {
            Some(workspace) => checked_key_workspace(Some(workspace))?,
            None => existing.key_workspace.clone(),
        };
        let moved = existing.base_url != base_url;
        let sealed = match change.api_key.as_deref().map(str::trim) {
            Some("") => None,
            Some(key) => Some(self.secrets.seal(key, &connection_secret_context(id))?),
            None if existing.base_url == base_url => {
                self.db
                    .read("SELECT api_key_sealed FROM cairn_connections WHERE id = ?1")
                    .bind(id)
                    .scalar::<Option<String>>()
                    .await?
            }
            None => None,
        };
        let saved = self.db.write(
            "UPDATE cairn_connections SET cloud_acknowledged_at = CASE WHEN base_url = ?2 THEN cloud_acknowledged_at END,
               cloud_acknowledged_by = CASE WHEN base_url = ?2 THEN cloud_acknowledged_by END, name = ?1, base_url = ?2, api_key_sealed = ?3, locality = ?4, enabled = ?5,
               version = version + 1, updated_at = ?6, updated_by = ?7, key_workspace = ?10
             WHERE id = ?8 AND version = ?9",
        )
        .bind(name)
        .bind(base_url)
        .bind(sealed)
        .bind(&change.locality)
        .bind(change.enabled)
        .bind(Utc::now().to_rfc3339())
        .bind(actor)
        .bind(id)
        .bind(expected_version)
        .bind(key_workspace)
        .execute()
        .await?;
        // A person's own key was entered for the address before (V0.13.66).
        if saved > 0 && moved {
            self.db
                .write("DELETE FROM own_ai_keys WHERE connection_id = ?1")
                .bind(id)
                .execute()
                .await?;
        }
        let current = self.get_cairn_connection(id).await?;
        Ok(if saved == 0 {
            CairnSaved::Stale(current)
        } else {
            CairnSaved::Saved(current)
        })
    }

    /// The day the connection's key ends; an empty text removes it.
    pub async fn set_cairn_connection_key_end(&self, id: &str, day: &str) -> Result<CairnConnection> {
        let day = Some(day.trim()).filter(|day| !day.is_empty());
        if day.is_some_and(|day| chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_err()) {
            repomemo_domain::bail_invalid!("Write the day the key ends as YYYY-MM-DD.");
        }
        self.db
            .write("UPDATE cairn_connections SET key_ends_on = ?1 WHERE id = ?2")
            .bind(day)
            .bind(id)
            .execute()
            .await?;
        self.get_cairn_connection(id).await
    }

    /// Records that an administrator accepted that a cloud connection's models receive what CAIRN sends them.
    pub async fn acknowledge_cairn_connection(&self, id: &str, actor: &str) -> Result<CairnConnection> {
        let saved = self.db.write(
            "UPDATE cairn_connections SET cloud_acknowledged_at = ?1, cloud_acknowledged_by = ?2, version = version + 1, updated_at = ?1
             WHERE id = ?3",
        )
        .bind(Utc::now().to_rfc3339())
        .bind(actor)
        .bind(id)
        .execute()
        .await?;
        if saved == 0 {
            repomemo_domain::bail_not_found!("The connection was not found.");
        }
        self.get_cairn_connection(id).await
    }

    /// Records or withdraws the confirmation that what CAIRN sends to a cloud connection leaves the network (V0.9.81). Withdrawing it
    /// also turns the connection off, so none of its models can be chosen until it is confirmed again.
    pub async fn set_cairn_connection_acknowledgement(
        &self,
        id: &str,
        acknowledged: bool,
        actor: &str,
    ) -> Result<CairnConnection> {
        let connection = self.get_cairn_connection(id).await?;
        if connection.locality != "cloud" {
            repomemo_domain::bail_invalid!("Only a connection that leaves your network needs this confirmation.");
        }
        if acknowledged {
            return self.acknowledge_cairn_connection(id, actor).await;
        }
        self.db.write(
            "UPDATE cairn_connections SET cloud_acknowledged_at = NULL, cloud_acknowledged_by = NULL, enabled = 0, version = version + 1,
               updated_at = ?1, updated_by = ?2 WHERE id = ?3",
        )
        .bind(Utc::now().to_rfc3339())
        .bind(actor)
        .bind(id)
        .execute()
        .await?;
        self.get_cairn_connection(id).await
    }

    /// Deletes a connection and the models that nothing uses. Refused while any of its models is used.
    pub async fn delete_cairn_connection(&self, id: &str) -> Result<()> {
        self.get_cairn_connection(id).await?;
        for model in self.list_cairn_models(Some(id)).await? {
            let uses = self.cairn_model_uses(&model.id).await?;
            if uses > 0 {
                repomemo_domain::bail_conflict!(
                    "{} is used in {uses} place{}; stop using it before the connection is deleted.",
                    model.display_name,
                    if uses == 1 { "" } else { "s" }
                );
            }
        }
        let mut transaction = self.db.begin().await?;
        transaction.query("UPDATE cairn_models SET fallback_model_id = NULL WHERE fallback_model_id IN (SELECT id FROM cairn_models WHERE connection_id = ?1)")
            .bind(id)
            .execute()
            .await?;
        transaction
            .query("DELETE FROM cairn_models WHERE connection_id = ?1")
            .bind(id)
            .execute()
            .await?;
        transaction
            .query("DELETE FROM cairn_connections WHERE id = ?1")
            .bind(id)
            .execute()
            .await?;
        transaction.commit().await?;
        Ok(())
    }

    /// The models of one connection, or of all, by name.
    pub async fn list_cairn_models(&self, connection_id: Option<&str>) -> Result<Vec<CairnModel>> {
        let rows = self
            .db
            .read(format!(
                "SELECT * FROM cairn_models WHERE connection_id = COALESCE(?1, connection_id) ORDER BY {} ASC, id ASC",
                dialect::ci(self.db.backend(), "display_name")
            ))
            .bind(connection_id)
            .fetch_all()
            .await?;
        Ok(rows.iter().map(model_from).collect::<Result<_, _>>()?)
    }

    pub async fn get_cairn_model(&self, id: &str) -> Result<CairnModel> {
        let row = self
            .db
            .read("SELECT * FROM cairn_models WHERE id = ?1")
            .bind(id)
            .fetch_optional()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("The model was not found."))?;
        Ok(model_from(&row)?)
    }

    pub async fn create_cairn_model(&self, new: NewCairnModel, actor: &str) -> Result<CairnModel> {
        self.insert_cairn_model(new, Some(actor)).await
    }

    /// A model added by the server itself, from what a workspace's provider named (V0.9.78).
    pub async fn import_cairn_model(&self, new: NewCairnModel) -> Result<CairnModel> {
        self.insert_cairn_model(new, None).await
    }

    async fn insert_cairn_model(&self, new: NewCairnModel, actor: Option<&str>) -> Result<CairnModel> {
        checked_choice(&new.purpose, MODEL_PURPOSES, "purpose")?;
        checked_choice(&new.tool_mode, TOOL_MODES, "tool mode")?;
        let display_name = checked_name(&new.display_name, "model")?;
        if new.model_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("A model needs the name its server knows it by.");
        }
        if new.context_tokens < 0 {
            repomemo_domain::bail_invalid!("The context size cannot be negative.");
        }
        self.get_cairn_connection(&new.connection_id).await?;
        self.check_fallback(None, &new.connection_id, &new.purpose, new.fallback_model_id.as_deref())
            .await?;
        let roles = roles_json(&new.roles)?;
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let inserted = self.db.write(
            "INSERT INTO cairn_models (id, connection_id, model_id, display_name, purpose, tool_mode, context_tokens, vision,
               evaluation_json, fallback_model_id, roles_json, enabled, created_at, updated_at, updated_by)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13, ?14)",
        )
        .bind(&id)
        .bind(&new.connection_id)
        .bind(new.model_id.trim())
        .bind(display_name)
        .bind(&new.purpose)
        .bind(&new.tool_mode)
        .bind(new.context_tokens)
        .bind(new.vision)
        .bind(new.evaluation.as_ref().map(Value::to_string))
        .bind(&new.fallback_model_id)
        .bind(roles)
        .bind(new.enabled)
        .bind(now)
        .bind(actor)
        .execute()
        .await;
        match inserted {
            Ok(_) => self.get_cairn_model(&id).await,
            Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
                repomemo_domain::bail_conflict!("That model is already in the catalog for this connection and purpose.")
            }
            Err(error) => Err(error.into()),
        }
    }

    /// What the model costs, as an administrator or its provider says.
    pub async fn set_cairn_model_prices(&self, id: &str, prices: ModelPrices) -> Result<CairnModel> {
        let all = [prices.input, prices.output, prices.cached];
        if all.into_iter().flatten().any(|price| !(0..=MAX_PRICE).contains(&price)) {
            repomemo_domain::bail_invalid!("A price is from 0 to 10,000 dollars for a million tokens.");
        }
        self.db
            .write("UPDATE cairn_models SET price_input = ?1, price_output = ?2, price_cached = ?3 WHERE id = ?4")
            .bind(prices.input)
            .bind(prices.output)
            .bind(prices.cached)
            .bind(id)
            .execute()
            .await?;
        self.get_cairn_model(id).await
    }

    /// Edits a model that was read at `expected_version`.
    pub async fn update_cairn_model(
        &self,
        id: &str,
        expected_version: i64,
        change: CairnModelChange,
        actor: &str,
    ) -> Result<CairnSaved<CairnModel>> {
        checked_choice(&change.tool_mode, TOOL_MODES, "tool mode")?;
        let display_name = checked_name(&change.display_name, "model")?;
        if change.context_tokens < 0 {
            repomemo_domain::bail_invalid!("The context size cannot be negative.");
        }
        let existing = self.get_cairn_model(id).await?;
        if existing.version != expected_version {
            return Ok(CairnSaved::Stale(existing));
        }
        self.check_fallback(
            Some(id),
            &existing.connection_id,
            &existing.purpose,
            change.fallback_model_id.as_deref(),
        )
        .await?;
        let roles = roles_json(&change.roles)?;
        let saved = self.db.write(
            "UPDATE cairn_models SET display_name = ?1, tool_mode = ?2, context_tokens = ?3, vision = ?4, evaluation_json = ?5,
               fallback_model_id = ?6, roles_json = ?7, enabled = ?8, version = version + 1, updated_at = ?9, updated_by = ?10
             WHERE id = ?11 AND version = ?12",
        )
        .bind(display_name)
        .bind(&change.tool_mode)
        .bind(change.context_tokens)
        .bind(change.vision)
        .bind(change.evaluation.as_ref().map(Value::to_string))
        .bind(&change.fallback_model_id)
        .bind(roles)
        .bind(change.enabled)
        .bind(Utc::now().to_rfc3339())
        .bind(actor)
        .bind(id)
        .bind(expected_version)
        .execute()
        .await?;
        let current = self.get_cairn_model(id).await?;
        Ok(if saved == 0 {
            CairnSaved::Stale(current)
        } else {
            CairnSaved::Saved(current)
        })
    }

    /// The rules of a fallback (V0.9.80): another model of the catalog with the same purpose, whose own fallbacks do not lead back to this
    /// one; and one that is as local as the model, so what was kept on the network never goes to a cloud server.
    async fn check_fallback(
        &self,
        model_id: Option<&str>,
        connection_id: &str,
        purpose: &str,
        fallback: Option<&str>,
    ) -> Result<()> {
        let Some(fallback) = fallback else { return Ok(()) };
        if model_id == Some(fallback) {
            repomemo_domain::bail_invalid!("A model cannot be its own fallback.");
        }
        let target = self
            .get_cairn_model(fallback)
            .await
            .map_err(|_| repomemo_domain::invalid!("The fallback model is not in the catalog."))?;
        if target.purpose != purpose {
            repomemo_domain::bail_invalid!("A fallback does the same work as the model: choose a {purpose} model.");
        }
        // No circle can be saved, so following the fallbacks always comes to an end.
        let mut next = target.fallback_model_id.clone();
        while let Some(id) = next {
            if model_id == Some(id.as_str()) {
                repomemo_domain::bail_invalid!(
                    "{} falls back to this model, so the two would only ask each other. Choose another.",
                    target.display_name
                );
            }
            next = self.get_cairn_model(&id).await?.fallback_model_id;
        }
        let own = self.get_cairn_connection(connection_id).await?;
        let theirs = self.get_cairn_connection(&target.connection_id).await?;
        if own.locality == "local" && theirs.locality != "local" {
            repomemo_domain::bail_invalid!(
                "A local model never falls back to a cloud model: what stays on your network would leave it."
            );
        }
        Ok(())
    }

    /// In how many places a model is used: workspace providers that name it, models that name it as their fallback and organizations
    /// that enable it or make it their default. The settings of workspaces that choose models add to this as they arrive.
    pub async fn cairn_model_uses(&self, model_id: &str) -> Result<i64> {
        let providers = self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM provider_settings WHERE {} = ?1",
                dialect::json_text(self.db.backend(), "metadata_json", "$.cairn_model_id")
            ))
            .bind(model_id)
            .scalar::<i64>()
            .await?;
        let fallbacks = self
            .db
            .read("SELECT COUNT(*) FROM cairn_models WHERE fallback_model_id = ?1")
            .bind(model_id)
            .scalar::<i64>()
            .await?;
        let organizations = self.organizations_using_cairn_model(model_id).await?;
        let workspaces = self.workspaces_using_cairn_model(model_id).await?;
        Ok(providers + fallbacks + organizations + workspaces)
    }

    /// Deletes a model. Refused while it is used.
    pub async fn delete_cairn_model(&self, id: &str) -> Result<()> {
        let model = self.get_cairn_model(id).await?;
        let uses = self.cairn_model_uses(id).await?;
        if uses > 0 {
            repomemo_domain::bail_conflict!(
                "{} is used in {uses} place{}; stop using it before it is deleted.",
                model.display_name,
                if uses == 1 { "" } else { "s" }
            );
        }
        self.db
            .write("DELETE FROM cairn_models WHERE id = ?1")
            .bind(id)
            .execute()
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn storage() -> (StorageEngine, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("repomemo-catalog-{}", Uuid::new_v4()));
        let storage = StorageEngine::open(crate::StorageConfig::new(dir.clone()))
            .await
            .unwrap();
        (storage, dir)
    }

    fn connection(key: Option<&str>) -> NewCairnConnection {
        NewCairnConnection {
            key_workspace: Some("wrkspc_1".to_owned()),
            kind: "openrouter".to_owned(),
            name: "OpenRouter".to_owned(),
            base_url: "https://openrouter.ai/".to_owned(),
            api_key: key.map(str::to_owned),
            locality: "cloud".to_owned(),
            enabled: true,
        }
    }

    fn model(connection_id: &str, model_id: &str) -> NewCairnModel {
        NewCairnModel {
            connection_id: connection_id.to_owned(),
            model_id: model_id.to_owned(),
            display_name: model_id.to_owned(),
            purpose: "text".to_owned(),
            tool_mode: "native".to_owned(),
            context_tokens: 32_000,
            vision: false,
            evaluation: None,
            fallback_model_id: None,
            roles: None,
            enabled: true,
        }
    }

    #[tokio::test]
    async fn a_key_is_stored_encrypted_and_never_appears_in_a_read() {
        let (storage, dir) = storage().await;
        let actor = storage.create_user("admin@example.com", "Admin", "hash").await.unwrap();
        let made = storage
            .create_cairn_connection(connection(Some("sk-secret-value")), &actor.id)
            .await
            .unwrap();
        assert!(made.has_key);
        assert_eq!(made.base_url, "https://openrouter.ai", "a trailing slash is dropped");
        // No read serializes the key.
        for read in [
            serde_json::to_string(&made).unwrap(),
            serde_json::to_string(&storage.list_cairn_connections().await.unwrap()).unwrap(),
            serde_json::to_string(&storage.get_cairn_connection(&made.id).await.unwrap()).unwrap(),
        ] {
            assert!(!read.contains("sk-secret-value"), "{read}");
            assert!(!read.contains("sealed"), "{read}");
        }
        // It is sealed at rest and opens only for the server.
        let stored = storage
            .db
            .read("SELECT api_key_sealed FROM cairn_connections WHERE id = ?1")
            .bind(&made.id)
            .scalar::<Option<String>>()
            .await
            .unwrap()
            .unwrap();
        assert!(!stored.contains("sk-secret-value"));
        assert_eq!(
            storage.cairn_connection_key(&made.id).await.unwrap().as_deref(),
            Some("sk-secret-value")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn a_key_is_kept_while_the_address_stays_and_dropped_when_it_moves() {
        let (storage, dir) = storage().await;
        let actor = storage.create_user("admin@example.com", "Admin", "hash").await.unwrap();
        let made = storage
            .create_cairn_connection(connection(Some("sk-kept")), &actor.id)
            .await
            .unwrap();
        let rename = |name: &str, base_url: &str| CairnConnectionChange {
            key_workspace: None,
            name: name.to_owned(),
            base_url: base_url.to_owned(),
            api_key: None,
            locality: "cloud".to_owned(),
            enabled: true,
        };
        let CairnSaved::Saved(renamed) = storage
            .update_cairn_connection(&made.id, 1, rename("Renamed", "https://openrouter.ai"), &actor.id)
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert_eq!((renamed.version, renamed.has_key), (2, true));
        assert_eq!(
            renamed.key_workspace.as_deref(),
            Some("wrkspc_1"),
            "kept when it is not named"
        );
        let mut unsafe_header = connection(None);
        unsafe_header.key_workspace = Some("wrkspc_1\r\nx: y".to_owned());
        assert!(storage.create_cairn_connection(unsafe_header, &actor.id).await.is_err());
        let CairnSaved::Saved(moved) = storage
            .update_cairn_connection(&made.id, 2, rename("Moved", "https://elsewhere.example"), &actor.id)
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert!(!moved.has_key, "a key is never carried to another address");
        // A stale save is refused with the current state.
        let stale = storage
            .update_cairn_connection(&made.id, 1, rename("Late", "https://elsewhere.example"), &actor.id)
            .await
            .unwrap();
        assert!(matches!(stale, CairnSaved::Stale(current) if current.name == "Moved"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn a_used_connection_and_a_used_model_cannot_be_deleted() {
        let (storage, dir) = storage().await;
        let actor = storage.create_user("admin@example.com", "Admin", "hash").await.unwrap();
        let connection = storage
            .create_cairn_connection(connection(None), &actor.id)
            .await
            .unwrap();
        let primary = storage
            .create_cairn_model(model(&connection.id, "vendor/primary"), &actor.id)
            .await
            .unwrap();
        let mut fallback = model(&connection.id, "vendor/fallback");
        fallback.purpose = "text".to_owned();
        let fallback = storage.create_cairn_model(fallback, &actor.id).await.unwrap();

        // A model another names as its fallback is in use, and so is the connection that holds it.
        let CairnSaved::Saved(_) = storage
            .update_cairn_model(
                &primary.id,
                1,
                CairnModelChange {
                    display_name: "Primary".to_owned(),
                    tool_mode: "native".to_owned(),
                    context_tokens: 32_000,
                    vision: false,
                    evaluation: None,
                    fallback_model_id: Some(fallback.id.clone()),
                    roles: Some(vec!["member".to_owned()]),
                    enabled: true,
                },
                &actor.id,
            )
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert_eq!(storage.cairn_model_uses(&fallback.id).await.unwrap(), 1);
        assert!(storage.delete_cairn_model(&fallback.id).await.is_err());
        assert!(storage.delete_cairn_connection(&connection.id).await.is_err());
        assert_eq!(storage.list_cairn_models(Some(&connection.id)).await.unwrap().len(), 2);

        // A workspace provider that names a model uses it too.
        let workspace = storage.create_workspace("Space").await.unwrap();
        let provider = ProviderSettings {
            id: String::new(),
            workspace_id: Some(workspace.id.clone()),
            provider_type: "ollama".to_owned(),
            name: "Local".to_owned(),
            base_url: Some("http://localhost:11434".to_owned()),
            model: Some("vendor/primary".to_owned()),
            embedding_model: None,
            enabled: true,
            metadata: serde_json::json!({"cairn_model_id": primary.id}),
            api_key: None,
        };
        storage.save_provider_settings(provider).await.unwrap();
        assert_eq!(storage.cairn_model_uses(&primary.id).await.unwrap(), 1);
        assert!(storage.delete_cairn_model(&primary.id).await.is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn an_unused_connection_is_deleted_with_its_models_and_a_model_is_added_once() {
        let (storage, dir) = storage().await;
        let actor = storage.create_user("admin@example.com", "Admin", "hash").await.unwrap();
        let connection = storage
            .create_cairn_connection(connection(None), &actor.id)
            .await
            .unwrap();
        storage
            .create_cairn_model(model(&connection.id, "vendor/once"), &actor.id)
            .await
            .unwrap();
        assert!(
            storage
                .create_cairn_model(model(&connection.id, "vendor/once"), &actor.id)
                .await
                .is_err(),
            "the same model, connection and purpose twice"
        );
        let mut invalid = model(&connection.id, "vendor/bad");
        invalid.purpose = "audio".to_owned();
        assert!(storage.create_cairn_model(invalid, &actor.id).await.is_err());
        storage.delete_cairn_connection(&connection.id).await.unwrap();
        assert!(storage.list_cairn_connections().await.unwrap().is_empty());
        assert!(storage.list_cairn_models(None).await.unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod fallback_tests {
    use super::*;

    async fn storage() -> (StorageEngine, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("repomemo-fallback-{}", Uuid::new_v4()));
        let storage = StorageEngine::open(crate::StorageConfig::new(dir.clone()))
            .await
            .unwrap();
        (storage, dir)
    }

    async fn connection(storage: &StorageEngine, actor: &str, locality: &str) -> CairnConnection {
        storage
            .create_cairn_connection(
                NewCairnConnection {
                    key_workspace: None,
                    kind: if locality == "cloud" { "openrouter" } else { "ollama" }.to_owned(),
                    name: format!("{locality} server"),
                    base_url: format!("https://{locality}.example"),
                    api_key: None,
                    locality: locality.to_owned(),
                    enabled: true,
                },
                actor,
            )
            .await
            .unwrap()
    }

    async fn model(
        storage: &StorageEngine,
        actor: &str,
        connection: &CairnConnection,
        name: &str,
        purpose: &str,
    ) -> CairnModel {
        storage
            .create_cairn_model(
                NewCairnModel {
                    connection_id: connection.id.clone(),
                    model_id: name.to_owned(),
                    display_name: name.to_owned(),
                    purpose: purpose.to_owned(),
                    tool_mode: "native".to_owned(),
                    context_tokens: 8192,
                    vision: false,
                    evaluation: None,
                    fallback_model_id: None,
                    roles: None,
                    enabled: true,
                },
                actor,
            )
            .await
            .unwrap()
    }

    fn change_of(model: &CairnModel, fallback: Option<&str>) -> CairnModelChange {
        CairnModelChange {
            display_name: model.display_name.clone(),
            tool_mode: model.tool_mode.clone(),
            context_tokens: model.context_tokens,
            vision: model.vision,
            evaluation: None,
            fallback_model_id: fallback.map(str::to_owned),
            roles: None,
            enabled: true,
        }
    }

    #[tokio::test]
    async fn a_fallback_is_as_local_as_the_model_does_the_same_work_and_never_leads_back() {
        let (storage, dir) = storage().await;
        let actor = storage
            .create_user("admin@example.com", "Admin", "hash")
            .await
            .unwrap()
            .id;
        let (local, cloud) = (
            connection(&storage, &actor, "local").await,
            connection(&storage, &actor, "cloud").await,
        );
        let primary = model(&storage, &actor, &local, "local-primary", "text").await;
        let local_spare = model(&storage, &actor, &local, "local-spare", "text").await;
        let cloud_spare = model(&storage, &actor, &cloud, "cloud-spare", "text").await;
        let embedding = model(&storage, &actor, &local, "local-embed", "embedding").await;

        // A local model never falls back to a cloud one; another local model, or another cloud one, is fine.
        let refused = |result: Result<CairnSaved<CairnModel>>| result.unwrap_err().to_string();
        assert!(refused(
            storage
                .update_cairn_model(&primary.id, 1, change_of(&primary, Some(&cloud_spare.id)), &actor)
                .await
        )
        .contains("never falls back to a cloud"));
        assert!(refused(
            storage
                .update_cairn_model(&primary.id, 1, change_of(&primary, Some(&embedding.id)), &actor)
                .await
        )
        .contains("same work"));
        assert!(refused(
            storage
                .update_cairn_model(&primary.id, 1, change_of(&primary, Some(&primary.id)), &actor)
                .await
        )
        .contains("own fallback"));
        let CairnSaved::Saved(primary) = storage
            .update_cairn_model(&primary.id, 1, change_of(&primary, Some(&local_spare.id)), &actor)
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert_eq!(primary.fallback_model_id.as_deref(), Some(local_spare.id.as_str()));

        // A cloud model may fall back to a local one. A fallback may have its own (V0.13.60), but none leads back to the model.
        let CairnSaved::Saved(_) = storage
            .update_cairn_model(
                &cloud_spare.id,
                1,
                change_of(&cloud_spare, Some(&local_spare.id)),
                &actor,
            )
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert!(refused(
            storage
                .update_cairn_model(&local_spare.id, 1, change_of(&local_spare, Some(&primary.id)), &actor)
                .await
        )
        .contains("only ask each other"));
        let third = model(&storage, &actor, &local, "local-third", "text").await;
        let CairnSaved::Saved(third) = storage
            .update_cairn_model(&third.id, 1, change_of(&third, Some(&primary.id)), &actor)
            .await
            .unwrap()
        else {
            panic!("saved")
        };
        assert_eq!(third.fallback_model_id.as_deref(), Some(primary.id.as_str()));
        assert!(refused(
            storage
                .update_cairn_model(&local_spare.id, 1, change_of(&local_spare, Some(&third.id)), &actor)
                .await
        )
        .contains("only ask each other"));
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod price_tests {
    use super::ModelPrices;

    #[test]
    fn a_call_costs_its_tokens_times_their_prices_and_is_unknown_without_them() {
        let prices = ModelPrices {
            input: Some(4_000_000),
            output: Some(20_000_000),
            cached: Some(200_000),
        };
        // 10,000 read of which 8,000 were reused, and 500 written: $0.008 + $0.0016 + $0.01.
        assert_eq!(prices.cost(10_000, 8_000, 500), Some(19_600));
        assert_eq!(
            ModelPrices { cached: None, ..prices }.cost(10_000, 8_000, 500),
            Some(50_000)
        );
        assert_eq!(ModelPrices { output: None, ..prices }.cost(1, 0, 1), None);
    }
}

#[cfg(test)]
mod acknowledgement_tests {
    use super::*;

    #[tokio::test]
    async fn a_cloud_connection_is_usable_only_while_it_is_on_and_confirmed() {
        let dir = std::env::temp_dir().join(format!("repomemo-ack-{}", Uuid::new_v4()));
        let storage = StorageEngine::open(crate::StorageConfig::new(dir.clone()))
            .await
            .unwrap();
        let actor = storage
            .create_user("admin@example.com", "Admin", "hash")
            .await
            .unwrap()
            .id;
        let new = |kind: &str, locality: &str| NewCairnConnection {
            key_workspace: None,
            kind: kind.to_owned(),
            name: locality.to_owned(),
            base_url: format!("https://{locality}.example"),
            api_key: None,
            locality: locality.to_owned(),
            enabled: true,
        };
        let local = storage
            .create_cairn_connection(new("ollama", "local"), &actor)
            .await
            .unwrap();
        let cloud = storage
            .create_cairn_connection(new("openrouter", "cloud"), &actor)
            .await
            .unwrap();
        assert!(local.is_usable(), "a local connection needs no confirmation");
        assert!(!cloud.is_usable(), "a cloud connection that was never confirmed is not");
        assert!(storage
            .set_cairn_connection_acknowledgement(&local.id, true, &actor)
            .await
            .is_err());

        let confirmed = storage
            .set_cairn_connection_acknowledgement(&cloud.id, true, &actor)
            .await
            .unwrap();
        assert!(confirmed.is_usable());
        assert_eq!(confirmed.cloud_acknowledged_by.as_deref(), Some(actor.as_str()));
        // An old confirmation never covers a new destination, on or off (V0.13.74).
        let change = |base_url: &str| CairnConnectionChange {
            name: "cloud".to_owned(),
            base_url: base_url.to_owned(),
            api_key: None,
            key_workspace: None,
            locality: "cloud".to_owned(),
            enabled: false,
        };
        let mut version = confirmed.version;
        for (address, kept) in [("https://cloud.example", true), ("https://other.example", false)] {
            let saved = storage.update_cairn_connection(&cloud.id, version, change(address), &actor);
            let CairnSaved::Saved(saved) = saved.await.unwrap() else {
                panic!("the version is current");
            };
            assert_eq!(saved.cloud_acknowledged_at.is_some(), kept, "{address}");
            version = saved.version;
        }
        let withdrawn = storage
            .set_cairn_connection_acknowledgement(&cloud.id, false, &actor)
            .await
            .unwrap();
        assert!(!withdrawn.is_usable() && !withdrawn.enabled && withdrawn.cloud_acknowledged_at.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
