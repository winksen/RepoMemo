//! An organization's CAIRN settings (V0.9.82): the catalog models it uses, its default model and whether its workspaces start in
//! Agent mode. One versioned policy for each organization; a change names the version it read.

use serde::{Deserialize, Serialize};

use super::*;
use crate::cairn_catalog::CairnSaved;

/// The Agent-mode default of an organization's workspaces.
pub const AGENT_MODES: &[&str] = &["auto", "agent", "jobs"];
/// The most models an organization enables.
pub const ORGANIZATION_MODELS_MAX: usize = 50;

/// What CAIRN may do, see, send and spend (V0.9.91 on), set by an organization and tightened by a workspace: a workspace can only
/// turn more off or make a limit stricter, never loosen what its organization set. Rows add fields here, and an older policy reads with
/// their defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guardrails {
    /// CAIRN tools and jobs turned off, by name (V0.9.91).
    #[serde(default)]
    pub tools_off: Vec<String>,
    /// The most changes one confirmation may make (V0.9.92); none keeps the default of 200. A workspace's is never higher than its
    /// organization's.
    #[serde(default)]
    pub max_changes: Option<i64>,
    /// The number of changes above which the person types the number to confirm (V0.9.92). None keeps today's rule: only after CAIRN
    /// read content from outside the workspace, above ten. A workspace's is never higher than its organization's.
    #[serde(default)]
    pub type_to_confirm_from: Option<i64>,
    /// Folders CAIRN does not read (V0.9.93): a workspace's own, so an organization sets none. Their subfolders are closed too.
    #[serde(default)]
    pub closed_folder_ids: Vec<String>,
    /// What happens to a secret in text on its way to a model outside the network (V0.9.94): `mask` replaces it with a marker, the
    /// default, and `refuse` sends nothing. A workspace can only choose the stricter.
    #[serde(default)]
    pub secrets_for_cloud: Option<String>,
    /// Also replace email addresses and phone numbers on the way to a model outside the network (V0.9.95); off by default. A workspace
    /// can turn it on, never off when its organization has it on.
    #[serde(default)]
    pub mask_personal_data: bool,
    /// Only models on the network are used (V0.13.70). A workspace can turn it on, never off when its organization has it on.
    #[serde(default)]
    pub local_only: bool,
    /// The most CAIRN runs a person may make in a day, in the organization's workspaces (V0.9.96); counted from the stored runs, from
    /// midnight UTC. A workspace's is never higher than its organization's.
    #[serde(default)]
    pub daily_runs_per_person: Option<i64>,
    /// The most tokens a person's runs may use in a day (V0.9.96).
    #[serde(default)]
    pub daily_tokens_per_person: Option<i64>,
    /// The most tokens one chat may use before a new one has to be started (V0.11.322).
    #[serde(default)]
    pub tokens_per_chat: Option<i64>,
    /// Owners and admins are not stopped by these budgets (V0.9.96).
    #[serde(default)]
    pub budget_exempt_admins: bool,
    /// The most tokens the organization's CAIRN runs use in a month (V0.9.97); an organization's own setting.
    #[serde(default)]
    pub monthly_token_budget: Option<i64>,
    /// The most its runs may cost in a month, in US dollars (V0.13.79); counted for the runs whose price is known.
    #[serde(default)]
    pub monthly_cost_budget: Option<i64>,
    /// What happens at the cap: `stop`, the default, or `local_only`, which keeps models on the network answering.
    #[serde(default)]
    pub at_budget: Option<String>,
    /// An answer about the workspace's content that cites nothing it read is not shown (V0.9.98). A workspace can turn it on, never
    /// off when its organization has it on.
    #[serde(default)]
    pub strict_citations: bool,
    /// The most routines a person may have in a workspace, and the most a workspace may have (V0.9.99); none keeps the default of 10.
    #[serde(default)]
    pub routines_per_person: Option<i64>,
    #[serde(default)]
    pub routines_per_workspace: Option<i64>,
    /// The kinds of schedule a routine may have (`daily`, `weekly`, `monthly`); none allows every kind.
    #[serde(default)]
    pub routine_schedules: Option<Vec<String>>,
    /// Whether routines that run on an event are allowed; none allows them.
    #[serde(default)]
    pub event_routines: Option<bool>,
    /// How many days an organization keeps CAIRN's run history, its chats and its people's personal memory in its workspaces (V0.9.100);
    /// none keeps what the server's own settings keep. The shorter of this and the server's applies.
    #[serde(default)]
    pub retention_trace_days: Option<i64>,
    #[serde(default)]
    pub retention_chat_days: Option<i64>,
    #[serde(default)]
    pub retention_memory_days: Option<i64>,
    /// Whether the MCP endpoint serves the workspaces, and whether outside agents may propose into the inbox, and how many proposals wait
    /// at most (V0.9.101). None keeps them on and the bound at 50. A workspace can only turn them off or lower the bound.
    #[serde(default)]
    pub mcp_enabled: Option<bool>,
    #[serde(default)]
    pub inbox_enabled: Option<bool>,
    #[serde(default)]
    pub inbox_bound: Option<i64>,
    /// Whether CAIRN reads and proposes personal memory in the workspaces (V0.9.111), and the most entries it keeps for a person. None
    /// keeps it on, at the 40 entries a person has. A workspace can only turn it off; the cap is the organization's.
    #[serde(default)]
    pub personal_memory_enabled: Option<bool>,
    #[serde(default)]
    pub personal_memory_max_entries: Option<i64>,
}

/// The longest an organization can ask to keep anything, in days.
pub const MAX_RETENTION_DAYS: i64 = 3_650;

/// The largest monthly amount that can be set, in US dollars.
pub const MAX_MONTHLY_DOLLARS: i64 = 10_000_000;

/// The largest monthly budget that can be set.
pub const MAX_MONTHLY_TOKENS: i64 = 10_000_000_000;

/// The largest budgets that can be set: a budget is a limit, so there is a ceiling on how loose it may be.
pub const MAX_DAILY_RUNS: i64 = 10_000;
pub const MAX_DAILY_TOKENS: i64 = 100_000_000;

/// The most changes one confirmation makes when nothing sets less.
pub const DEFAULT_MAX_CHANGES: i64 = 200;

/// What an organization decided about CAIRN. More fields arrive with the rows that add guardrails, retention and preferences, and
/// an older policy reads with their defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizationCairnPolicy {
    /// The catalog models the organization uses; none until it chooses.
    #[serde(default)]
    pub enabled_model_ids: Vec<String>,
    /// The model its workspaces use unless they choose another of those enabled.
    #[serde(default)]
    pub default_model_id: Option<String>,
    /// `auto` starts a workspace in Agent mode only for a model that took the live evaluation (V0.9.79), `agent` and `jobs` set the
    /// mode for every workspace that has not chosen its own.
    #[serde(default = "auto_mode")]
    pub agent_mode: String,
    /// The roles that may use a model, by model id (V0.9.87): *cloud models for members and up*. A model with no entry is open to
    /// everyone who may use AI. Owners and admins always may, so nobody is locked out of a model they administer.
    #[serde(default)]
    pub model_roles: std::collections::BTreeMap<String, Vec<String>>,
    /// What CAIRN may do in the organization's workspaces (V0.9.91 on).
    #[serde(default)]
    pub guardrails: Guardrails,
    /// The organization's instructions for CAIRN (V0.9.109), read into every run in its workspaces. The settings' version is the
    /// instructions' version: a save that changes them is a new version, and the trace of a run names it.
    #[serde(default)]
    pub instructions: String,
    /// The organization's knowledge workspace (V0.9.110): its current memory cards and verified playbooks are offered in every other
    /// workspace of the organization, to the people who can read it. None until the organization chooses one.
    #[serde(default)]
    pub knowledge_workspace_id: Option<String>,
    /// What people who have not chosen get (V0.9.115): the language and length of answers, whether steps show open, and Agent or Jobs.
    /// A person's own choice wins. The models are not defaults: the organization's default model is its own setting.
    #[serde(default)]
    pub preference_defaults: crate::cairn_preferences::CairnPreferences,
    /// The organization's greeting and starter questions (V0.9.116).
    #[serde(default)]
    pub welcome: Welcome,
}

/// CAIRN's greeting line and starter questions (V0.9.116), written by an organization or a workspace. Set, they replace the template's
/// suggested questions and the standard greeting; a workspace's own replaces its organization's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    /// One line shown where CAIRN says hello; empty keeps the standard one.
    #[serde(default)]
    pub greeting: String,
    /// Up to six questions offered to start a chat; none keeps the template's.
    #[serde(default)]
    pub questions: Vec<String>,
}

/// The longest greeting, and question, in characters, and the most questions.
pub const GREETING_CHARS: usize = repomemo_domain::limits::GREETING_CHARS;
pub const QUESTION_CHARS: usize = 140;
pub const QUESTIONS_MAX: usize = 6;

impl Welcome {
    /// The greeting and questions as they are kept: trimmed, without blanks or repeats, within the bounds.
    pub fn checked(self) -> Result<Welcome> {
        let greeting = self.greeting.trim().to_owned();
        if greeting.contains('\n') || greeting.chars().count() > GREETING_CHARS {
            repomemo_domain::bail_invalid!("The greeting is one line of at most {GREETING_CHARS} characters.");
        }
        let mut questions: Vec<String> = Vec::new();
        for question in self.questions {
            let question = question.trim().to_owned();
            if question.is_empty() || questions.contains(&question) {
                continue;
            }
            if question.contains('\n') || question.chars().count() > QUESTION_CHARS {
                repomemo_domain::bail_invalid!(
                    "A starter question is one line of at most {QUESTION_CHARS} characters."
                );
            }
            questions.push(question);
        }
        if questions.len() > QUESTIONS_MAX {
            repomemo_domain::bail_invalid!("There are at most {QUESTIONS_MAX} starter questions.");
        }
        Ok(Welcome { greeting, questions })
    }

    /// This welcome where it says something, the other where it does not: the greeting and the questions are chosen apart.
    pub fn or(self, other: Welcome) -> Welcome {
        Welcome {
            greeting: if self.greeting.is_empty() {
                other.greeting
            } else {
                self.greeting
            },
            questions: if self.questions.is_empty() {
                other.questions
            } else {
                self.questions
            },
        }
    }
}

/// The most characters of the organization's instructions.
pub const ORGANIZATION_INSTRUCTIONS_CHARS: usize = repomemo_domain::limits::ORGANIZATION_INSTRUCTIONS_CHARS;

fn auto_mode() -> String {
    "auto".to_owned()
}

impl Default for OrganizationCairnPolicy {
    fn default() -> Self {
        Self {
            enabled_model_ids: Vec::new(),
            default_model_id: None,
            agent_mode: auto_mode(),
            model_roles: Default::default(),
            guardrails: Default::default(),
            instructions: String::new(),
            knowledge_workspace_id: None,
            preference_defaults: Default::default(),
            welcome: Default::default(),
        }
    }
}

/// An organization's settings with the version to name when changing them. `version` is 0 for an organization that never saved any.
#[derive(Debug, Clone, Serialize)]
pub struct OrganizationCairnSettings {
    pub organization_id: String,
    pub version: i64,
    #[serde(flatten)]
    pub policy: OrganizationCairnPolicy,
    pub updated_at: Option<String>,
    /// Who saved them last; *Former member* once their account is anonymized.
    pub updated_by: Option<String>,
}

type SettingsRow = (i64, String, String, Option<String>);

fn settings_from(organization_id: &str, row: Option<SettingsRow>) -> OrganizationCairnSettings {
    match row {
        None => OrganizationCairnSettings {
            organization_id: organization_id.to_owned(),
            version: 0,
            policy: OrganizationCairnPolicy::default(),
            updated_at: None,
            updated_by: None,
        },
        Some((version, policy, updated_at, updated_by)) => OrganizationCairnSettings {
            organization_id: organization_id.to_owned(),
            version,
            policy: serde_json::from_str(&policy).unwrap_or_default(),
            updated_at: Some(updated_at),
            updated_by,
        },
    }
}

const SELECT_SETTINGS: &str = "SELECT s.version, s.policy_json, s.updated_at, u.display_name
   FROM organization_cairn_settings s LEFT JOIN users u ON u.id = s.updated_by WHERE s.organization_id = ?1";

impl StorageEngine {
    /// The settings of an organization, or the defaults at version 0 when it never saved any.
    pub async fn get_organization_cairn_settings(&self, organization_id: &str) -> Result<OrganizationCairnSettings> {
        let row = self
            .db
            .read(SELECT_SETTINGS)
            .bind(organization_id)
            .fetch_optional_as()
            .await?;
        Ok(settings_from(organization_id, row))
    }

    /// Saves the settings an administrator read at `expected_version` (0 for none yet). A save made on an older version is returned
    /// with the current settings instead of overwriting them.
    pub async fn save_organization_cairn_settings(
        &self,
        organization_id: &str,
        expected_version: i64,
        policy: &OrganizationCairnPolicy,
        actor: &str,
    ) -> Result<CairnSaved<OrganizationCairnSettings>> {
        let now = Utc::now().to_rfc3339();
        let json = serde_json::to_string(policy)?;
        let saved = if expected_version == 0 {
            self.db.write(
                "INSERT INTO organization_cairn_settings (organization_id, policy_json, version, updated_at, updated_by)
                 VALUES (?1, ?2, 1, ?3, ?4) ON CONFLICT DO NOTHING",
            )
            .bind(organization_id)
            .bind(&json)
            .bind(&now)
            .bind(actor)
            .execute()
            .await?
        } else {
            self.db.write(
                "UPDATE organization_cairn_settings SET policy_json = ?2, version = version + 1, updated_at = ?3, updated_by = ?4
                 WHERE organization_id = ?1 AND version = ?5",
            )
            .bind(organization_id)
            .bind(&json)
            .bind(&now)
            .bind(actor)
            .bind(expected_version)
            .execute()
            .await?
        };
        let current = self.get_organization_cairn_settings(organization_id).await?;
        Ok(if saved == 0 {
            CairnSaved::Stale(current)
        } else {
            CairnSaved::Saved(current)
        })
    }

    /// How many organizations enable a model or make it their default.
    pub async fn organizations_using_cairn_model(&self, model_id: &str) -> Result<i64> {
        let enabled = dialect::json_items(self.db.backend(), "s.policy_json", "$.enabled_model_ids");
        let default = dialect::json_text(self.db.backend(), "s.policy_json", "$.default_model_id");
        Ok(self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM organization_cairn_settings s
             WHERE EXISTS (SELECT 1 FROM {enabled} WHERE value = ?1) OR {default} = ?1"
            ))
            .bind(model_id)
            .scalar::<i64>()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn settings_are_versioned_and_a_stale_save_returns_the_current_ones(storage) {
                            let owner = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
            let organization = storage
                .create_organization_with(&owner.id, "Org", None, None)
                .await
                .unwrap();

            // An organization that never saved any has the defaults at version 0.
            let none = storage.get_organization_cairn_settings(&organization.id).await.unwrap();
            assert_eq!(
                (
                    none.version,
                    none.policy.agent_mode.as_str(),
                    none.policy.enabled_model_ids.len()
                ),
                (0, "auto", 0)
            );

            let policy = OrganizationCairnPolicy {
                enabled_model_ids: vec!["a".to_owned(), "b".to_owned()],
                default_model_id: Some("a".to_owned()),
                agent_mode: "jobs".to_owned(),
                model_roles: Default::default(),
                guardrails: Default::default(),
                instructions: String::new(),
                knowledge_workspace_id: None,
                preference_defaults: Default::default(),
                welcome: Default::default(),
            };
            let CairnSaved::Saved(first) = storage
                .save_organization_cairn_settings(&organization.id, 0, &policy, &owner.id)
                .await
                .unwrap()
            else {
                panic!("saved")
            };
            assert_eq!((first.version, first.updated_by.as_deref()), (1, Some("Owner")));
            assert_eq!(first.policy, policy);
            assert_eq!(storage.organizations_using_cairn_model("b").await.unwrap(), 1);

            // A second first save, and a save on an old version, are stale and change nothing.
            for old in [0, 5] {
                let stale = storage
                    .save_organization_cairn_settings(&organization.id, old, &OrganizationCairnPolicy::default(), &owner.id)
                    .await
                    .unwrap();
                assert!(matches!(stale, CairnSaved::Stale(current) if current.version == 1 && current.policy == policy));
            }
            let CairnSaved::Saved(second) = storage
                .save_organization_cairn_settings(&organization.id, 1, &OrganizationCairnPolicy::default(), &owner.id)
                .await
                .unwrap()
            else {
                panic!("saved")
            };
            assert_eq!(second.version, 2);
            assert_eq!(storage.organizations_using_cairn_model("a").await.unwrap(), 0);
        }
    }
}
