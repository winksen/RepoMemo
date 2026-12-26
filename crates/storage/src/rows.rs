//! The rows read from the database and how they become the domain's types.

use super::*;

/// Reads each struct from a row of either database, its fields in the order the statement selects them.
macro_rules! read_in_order {
    ($($name:ident { $($field:ident),+ $(,)? })+) => {$(
        impl db::FromDbRow for $name {
            fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
                let mut read = 0;
                Ok(Self {
                    $($field: {
                        read += 1;
                        row.get(read - 1)?
                    },)+
                })
            }
        }
    )+};
}

read_in_order! {
    WorkspaceRow { id, name, created_at, updated_at, settings_json }
    OrganizationRow { id, name, role, created_at, updated_at, description, icon, guest }
    OrganizationMemberRow { id, email, display_name, role, created_at }
    SharedWorkspaceRow { id, name, created_at, updated_at, settings_json, organization_id, role }
    WorkspaceMemberRow { id, email, display_name, role, created_at, updated_at }
    SourceRow { id, workspace_id, source_type, name, root_uri, last_indexed_at, status, metadata_json, created_at, updated_at }
    ArtifactSummaryRow { id, workspace_id, source_id, source_name, artifact_type, title, path, content_hash, mime_type, language, size_bytes, created_at, updated_at, indexed_at }
    ArtifactDetailRow { id, workspace_id, source_id, source_name, artifact_type, title, path, content_hash, mime_type, language, size_bytes, created_at, updated_at, indexed_at, index_version, source_metadata_json, metadata_json }
    ChunkRow { id, artifact_id, workspace_id, chunk_index, text, token_count, start_line, end_line, heading_path, content_hash, embedding_status, metadata_json }
    SymbolRow { id, artifact_id, workspace_id, kind, name, signature, start_line, end_line, metadata_json }
    SearchResultRow { artifact_id, chunk_id, title, path, artifact_type, language, snippet, start_line, end_line, score, source_name }
    EmbeddingCandidateRow { chunk_id, artifact_id, title, path, artifact_type, language, text, start_line, end_line, source_name }
    EmbeddingSearchRow { chunk_id, artifact_id, title, path, artifact_type, language, text, start_line, end_line, source_name, vector_blob }
    EmbeddingCandidate { chunk_id, title, path, artifact_type, heading_path, text }
    IndexingJobRow { id, workspace_id, source_id, kind, status, stage, progress_current, progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id }
    WorkspaceActivityRow { id, workspace_id, actor_id, actor_email, actor_display_name, action, subject_type, subject_id, summary, created_at }
    ProviderSettingsRow { id, workspace_id, provider_type, name, base_url, model, embedding_model, enabled, metadata_json }
    CollaborationTaskRow { id, workspace_id, number, version, title, description, status, priority, assignee_id, assignee_email, assignee_display_name, creator_id, creator_email, creator_display_name, artifact_id, project_id, project_name, milestone_id, milestone_name, parent_task_id, state_id, state_name, parent_number, child_count, open_child_count, open_blocker_count, blocks_count, labels_json, due_at, completed_at, created_at, updated_at }
    SavedSearchRow { id, workspace_id, name, query, artifact_types_json, languages_json, source_ids_json, result_limit, shared, creator_id, creator_email, creator_display_name, created_at, updated_at }
    AgentConversationRow { id, workspace_id, title, turn_count, created_at, updated_at, shared, all_workspaces, origin, cairn_model_id }
    AgentTurnRow { id, conversation_id, position, label, request_json, reply_json, created_at }
    TaskChecklistItemRow { id, task_id, workspace_id, body, position, completed_at, completed_by_id, completed_by_email, completed_by_display_name, creator_id, creator_email, creator_display_name, created_at, updated_at }
    ArtifactCommentRow { id, workspace_id, artifact_id, author_id, author_email, author_display_name, body, created_at, updated_at }
    ArtifactLifecycleRow { artifact_id, workspace_id, status, owner_id, owner_email, owner_display_name, review_note, reviewer_id, reviewer_email, reviewer_display_name, reviewed_at, superseded_by_artifact_id, created_at, updated_at }
    ArtifactLifecycleEventRow { id, artifact_id, actor_id, actor_email, actor_display_name, action, detail, created_at }
    SharedNotificationRow { id, workspace_id, notification_type, title, body, href, read_at, created_at }
    MemoryCardRow { id, workspace_id, title, body_markdown, source, confidence, created_at, updated_at, metadata_json }
    MemoryCardSummaryRow { id, workspace_id, title, body_excerpt, source, evidence_count, created_at, updated_at }
    MemoryEvidenceRow { link_id, target_id, target_type, artifact_id, chunk_id, title, path, source_id, heading_path, review_status, start_line, end_line, commit }
}

/// `id, workspace_id, parent_id, name, created_at` and the number of files in it.
impl db::FromDbRow for Folder {
    fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            workspace_id: row.get(1)?,
            parent_id: row.get(2)?,
            name: row.get(3)?,
            created_at: row.get(4)?,
            file_count: row.get(5)?,
            closed_to_cairn: false,
        })
    }
}

#[derive(Debug)]
pub(crate) struct WorkspaceRow {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) settings_json: String,
}

/// `id, email, display_name, password_hash`, read by position from either database.
#[derive(Debug)]
pub(crate) struct UserRow {
    pub(crate) id: String,
    pub(crate) email: String,
    pub(crate) display_name: String,
    pub(crate) password_hash: String,
}

impl UserRow {
    pub(crate) fn from_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            email: row.get(1)?,
            display_name: row.get(2)?,
            password_hash: row.get(3)?,
        })
    }
}

/// `id, email, display_name, created_at, updated_at, last_connected_at`, read by position from either database.
#[derive(Debug)]
pub(crate) struct UserProfileRow {
    pub(crate) id: String,
    pub(crate) email: String,
    pub(crate) display_name: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) last_connected_at: Option<String>,
}

impl UserProfileRow {
    pub(crate) fn from_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            email: row.get(1)?,
            display_name: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
            last_connected_at: row.get(5)?,
        })
    }
}

#[derive(Debug)]
pub(crate) struct OrganizationRow {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) role: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) description: Option<String>,
    pub(crate) icon: Option<String>,
    pub(crate) guest: bool,
}

#[derive(Debug)]
pub(crate) struct OrganizationMemberRow {
    pub(crate) id: String,
    pub(crate) email: String,
    pub(crate) display_name: String,
    pub(crate) role: String,
    pub(crate) created_at: String,
}

#[derive(Debug)]
pub(crate) struct SharedWorkspaceRow {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) settings_json: String,
    pub(crate) organization_id: String,
    pub(crate) role: String,
}

#[derive(Debug)]
pub(crate) struct WorkspaceMemberRow {
    pub(crate) id: String,
    pub(crate) email: String,
    pub(crate) display_name: String,
    pub(crate) role: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct WorkspaceActivityRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) actor_id: Option<String>,
    pub(crate) actor_email: Option<String>,
    pub(crate) actor_display_name: Option<String>,
    pub(crate) action: String,
    pub(crate) subject_type: String,
    pub(crate) subject_id: Option<String>,
    pub(crate) summary: String,
    pub(crate) created_at: String,
}

#[derive(Debug)]
pub(crate) struct CollaborationTaskRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) number: i64,
    pub(crate) version: i64,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) status: String,
    pub(crate) priority: String,
    pub(crate) assignee_id: Option<String>,
    pub(crate) assignee_email: Option<String>,
    pub(crate) assignee_display_name: Option<String>,
    pub(crate) creator_id: String,
    pub(crate) creator_email: String,
    pub(crate) creator_display_name: String,
    pub(crate) artifact_id: Option<String>,
    pub(crate) project_id: Option<String>,
    pub(crate) project_name: Option<String>,
    pub(crate) milestone_id: Option<String>,
    pub(crate) milestone_name: Option<String>,
    pub(crate) parent_task_id: Option<String>,
    pub(crate) parent_number: Option<i64>,
    pub(crate) child_count: i64,
    pub(crate) open_child_count: i64,
    pub(crate) open_blocker_count: i64,
    pub(crate) blocks_count: i64,
    pub(crate) labels_json: String,
    pub(crate) state_id: Option<String>,
    pub(crate) state_name: Option<String>,
    pub(crate) due_at: Option<String>,
    pub(crate) completed_at: Option<String>,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct SavedSearchRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) name: String,
    pub(crate) query: String,
    pub(crate) artifact_types_json: String,
    pub(crate) languages_json: String,
    pub(crate) source_ids_json: String,
    pub(crate) result_limit: i64,
    pub(crate) shared: bool,
    pub(crate) creator_id: String,
    pub(crate) creator_email: String,
    pub(crate) creator_display_name: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

pub(crate) const AGENT_CONVERSATION_SELECT: &str = "SELECT conversation.id, conversation.workspace_id, conversation.title, (SELECT COUNT(*) FROM assistant_turns turn WHERE turn.conversation_id = conversation.id) AS turn_count, conversation.created_at, conversation.updated_at, CAST(CASE WHEN EXISTS (SELECT 1 FROM agent_conversation_shares share WHERE share.conversation_id = conversation.id) THEN 1 ELSE 0 END AS BIGINT) AS shared, conversation.all_workspaces AS all_workspaces, conversation.origin AS origin, conversation.cairn_model_id AS cairn_model_id FROM assistant_conversations conversation";

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct AgentConversationRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) title: String,
    pub(crate) turn_count: i64,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) shared: bool,
    pub(crate) all_workspaces: bool,
    pub(crate) origin: String,
    pub(crate) cairn_model_id: Option<String>,
}

impl From<AgentConversationRow> for AgentConversation {
    fn from(row: AgentConversationRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            title: row.title,
            turn_count: row.turn_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
            shared: row.shared,
            all_workspaces: row.all_workspaces,
            origin: row.origin,
            model_id: row.cairn_model_id,
        }
    }
}

#[derive(Debug)]
pub(crate) struct AgentTurnRow {
    pub(crate) id: String,
    pub(crate) conversation_id: String,
    pub(crate) position: i64,
    pub(crate) label: String,
    pub(crate) request_json: String,
    pub(crate) reply_json: String,
    pub(crate) created_at: String,
}

impl TryFrom<AgentTurnRow> for AgentTurn {
    type Error = anyhow::Error;

    fn try_from(row: AgentTurnRow) -> Result<Self> {
        Ok(Self {
            id: row.id,
            conversation_id: row.conversation_id,
            position: row.position,
            label: row.label,
            request: serde_json::from_str(&row.request_json).context("stored assistant request is not valid JSON")?,
            reply: serde_json::from_str(&row.reply_json).context("stored assistant reply is not valid JSON")?,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug)]
pub(crate) struct TaskChecklistItemRow {
    pub(crate) id: String,
    pub(crate) task_id: String,
    pub(crate) workspace_id: String,
    pub(crate) body: String,
    pub(crate) position: i64,
    pub(crate) completed_at: Option<String>,
    pub(crate) completed_by_id: Option<String>,
    pub(crate) completed_by_email: Option<String>,
    pub(crate) completed_by_display_name: Option<String>,
    pub(crate) creator_id: String,
    pub(crate) creator_email: String,
    pub(crate) creator_display_name: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct ArtifactCommentRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) artifact_id: String,
    pub(crate) author_id: String,
    pub(crate) author_email: String,
    pub(crate) author_display_name: String,
    pub(crate) body: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct ArtifactLifecycleRow {
    pub(crate) artifact_id: String,
    pub(crate) workspace_id: String,
    pub(crate) status: String,
    pub(crate) owner_id: Option<String>,
    pub(crate) owner_email: Option<String>,
    pub(crate) owner_display_name: Option<String>,
    pub(crate) review_note: String,
    pub(crate) reviewer_id: Option<String>,
    pub(crate) reviewer_email: Option<String>,
    pub(crate) reviewer_display_name: Option<String>,
    pub(crate) reviewed_at: Option<String>,
    pub(crate) superseded_by_artifact_id: Option<String>,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct ArtifactLifecycleEventRow {
    pub(crate) id: String,
    pub(crate) artifact_id: String,
    pub(crate) actor_id: Option<String>,
    pub(crate) actor_email: Option<String>,
    pub(crate) actor_display_name: Option<String>,
    pub(crate) action: String,
    pub(crate) detail: String,
    pub(crate) created_at: String,
}

#[derive(Debug)]
pub(crate) struct SharedNotificationRow {
    pub(crate) id: String,
    pub(crate) workspace_id: Option<String>,
    pub(crate) notification_type: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) href: String,
    pub(crate) read_at: Option<String>,
    pub(crate) created_at: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct SourceRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) source_type: String,
    pub(crate) name: String,
    pub(crate) root_uri: Option<String>,
    pub(crate) last_indexed_at: Option<String>,
    pub(crate) status: String,
    pub(crate) metadata_json: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct ArtifactSummaryRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) source_id: String,
    pub(crate) source_name: String,
    pub(crate) artifact_type: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) content_hash: String,
    pub(crate) mime_type: Option<String>,
    pub(crate) language: Option<String>,
    pub(crate) size_bytes: i64,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) indexed_at: Option<String>,
}

#[derive(Debug)]
pub(crate) struct ArtifactDetailRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) source_id: String,
    pub(crate) source_name: String,
    pub(crate) artifact_type: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) content_hash: String,
    pub(crate) mime_type: Option<String>,
    pub(crate) language: Option<String>,
    pub(crate) size_bytes: i64,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) indexed_at: Option<String>,
    pub(crate) index_version: i64,
    pub(crate) source_metadata_json: String,
    pub(crate) metadata_json: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct ChunkRow {
    pub(crate) id: String,
    pub(crate) artifact_id: String,
    pub(crate) workspace_id: String,
    pub(crate) chunk_index: i64,
    pub(crate) text: String,
    pub(crate) token_count: Option<i64>,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) heading_path: Option<String>,
    pub(crate) content_hash: String,
    pub(crate) embedding_status: String,
    pub(crate) metadata_json: String,
}

#[derive(Debug)]
pub(crate) struct SymbolRow {
    pub(crate) id: String,
    pub(crate) artifact_id: String,
    pub(crate) workspace_id: String,
    pub(crate) kind: String,
    pub(crate) name: String,
    pub(crate) signature: Option<String>,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) metadata_json: String,
}

/// `id, workspace_id, provider_type, name, base_url, model, embedding_model, enabled, metadata_json`, by position.
#[derive(Debug)]
pub(crate) struct ProviderSettingsRow {
    pub(crate) id: String,
    pub(crate) workspace_id: Option<String>,
    pub(crate) provider_type: String,
    pub(crate) name: String,
    pub(crate) base_url: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) embedding_model: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) metadata_json: String,
}

/// A passage the vector index named, with what a result needs.
#[derive(Debug)]
pub(crate) struct EmbeddingCandidateRow {
    pub(crate) chunk_id: String,
    pub(crate) artifact_id: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) artifact_type: String,
    pub(crate) language: Option<String>,
    pub(crate) text: String,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) source_name: String,
}

#[derive(Debug)]
pub(crate) struct EmbeddingSearchRow {
    pub(crate) chunk_id: String,
    pub(crate) artifact_id: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) artifact_type: String,
    pub(crate) language: Option<String>,
    pub(crate) text: String,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) source_name: String,
    pub(crate) vector_blob: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct IndexingJobRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) source_id: Option<String>,
    pub(crate) kind: String,
    pub(crate) status: String,
    pub(crate) stage: String,
    pub(crate) progress_current: i64,
    pub(crate) progress_total: Option<i64>,
    pub(crate) error_message: Option<String>,
    pub(crate) cancel_requested: i64,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) attempts: i64,
    pub(crate) next_attempt_at: Option<String>,
    pub(crate) artifact_id: Option<String>,
}

#[derive(Debug)]
pub(crate) struct MemoryCardRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) title: String,
    pub(crate) body_markdown: String,
    pub(crate) source: String,
    pub(crate) confidence: Option<f64>,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) metadata_json: String,
}

#[derive(Debug)]
pub(crate) struct MemoryCardSummaryRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) title: String,
    pub(crate) body_excerpt: String,
    pub(crate) source: String,
    pub(crate) evidence_count: i64,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Debug)]
pub(crate) struct MemoryEvidenceRow {
    pub(crate) link_id: String,
    pub(crate) target_id: String,
    pub(crate) target_type: String,
    pub(crate) artifact_id: Option<String>,
    pub(crate) chunk_id: Option<String>,
    pub(crate) title: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) source_id: Option<String>,
    pub(crate) heading_path: Option<String>,
    pub(crate) review_status: Option<String>,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) commit: Option<String>,
}

#[derive(Debug)]
pub(crate) struct SearchResultRow {
    pub(crate) artifact_id: String,
    pub(crate) chunk_id: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) artifact_type: String,
    pub(crate) language: Option<String>,
    pub(crate) snippet: String,
    pub(crate) start_line: Option<i64>,
    pub(crate) end_line: Option<i64>,
    pub(crate) score: f64,
    pub(crate) source_name: String,
}

impl From<WorkspaceRow> for Workspace {
    fn from(row: WorkspaceRow) -> Self {
        let settings = serde_json::from_str(&row.settings_json).unwrap_or_else(|_| Value::Object(Default::default()));

        Self {
            id: row.id,
            name: row.name,
            created_at: row.created_at,
            updated_at: row.updated_at,
            settings,
        }
    }
}

impl From<UserRow> for StoredUser {
    fn from(row: UserRow) -> Self {
        Self {
            user: SharedUser {
                id: row.id,
                display_name: row.display_name,
                email: Some(row.email),
            },
            password_hash: row.password_hash,
        }
    }
}

impl From<UserProfileRow> for UserProfile {
    fn from(row: UserProfileRow) -> Self {
        Self {
            user: SharedUser {
                id: row.id,
                display_name: row.display_name,
                email: Some(row.email),
            },
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_connected_at: row.last_connected_at,
        }
    }
}

impl From<OrganizationRow> for Organization {
    fn from(row: OrganizationRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            role: organization_role_from_db(&row.role).unwrap_or(OrganizationRole::Member),
            created_at: row.created_at,
            updated_at: row.updated_at,
            description: row.description,
            icon: row.icon,
            guest: row.guest,
        }
    }
}

impl TryFrom<OrganizationMemberRow> for OrganizationMember {
    type Error = anyhow::Error;

    fn try_from(row: OrganizationMemberRow) -> Result<Self> {
        Ok(Self {
            user: SharedUser {
                id: row.id,
                display_name: row.display_name,
                email: Some(row.email),
            },
            role: organization_role_from_db(&row.role)?,
            joined_at: row.created_at,
        })
    }
}

impl TryFrom<SharedWorkspaceRow> for SharedWorkspace {
    type Error = anyhow::Error;

    fn try_from(row: SharedWorkspaceRow) -> Result<Self> {
        Ok(Self {
            workspace: Workspace {
                id: row.id,
                name: row.name,
                created_at: row.created_at,
                updated_at: row.updated_at,
                settings: serde_json::from_str(&row.settings_json).unwrap_or(Value::Null),
            },
            organization_id: row.organization_id,
            role: workspace_role_from_db(&row.role)?,
        })
    }
}

impl TryFrom<WorkspaceMemberRow> for WorkspaceMember {
    type Error = anyhow::Error;

    fn try_from(row: WorkspaceMemberRow) -> Result<Self> {
        Ok(Self {
            user: SharedUser {
                id: row.id,
                display_name: row.display_name,
                email: Some(row.email),
            },
            role: workspace_role_from_db(&row.role)?,
            joined_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

impl From<WorkspaceActivityRow> for WorkspaceActivityEvent {
    fn from(row: WorkspaceActivityRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            actor: row.actor_id.map(|id| SharedUser {
                id,
                display_name: row.actor_display_name.unwrap_or_else(|| "Former member".to_owned()),
                email: row.actor_email,
            }),
            action: row.action,
            subject_type: row.subject_type,
            subject_id: row.subject_id,
            summary: row.summary,
            created_at: row.created_at,
        }
    }
}

impl From<CollaborationTaskRow> for CollaborationTask {
    fn from(row: CollaborationTaskRow) -> Self {
        // A task with no named state is in the built-in state of its status.
        let (state_id, state_name) = match row.state_id.clone() {
            Some(id) => (id, row.state_name.clone().unwrap_or_default()),
            None => (
                row.status.clone(),
                repomemo_domain::builtin_state_name(&row.status).to_owned(),
            ),
        };
        Self {
            state_id,
            state_name,
            id: row.id,
            workspace_id: row.workspace_id,
            number: row.number,
            key: format!("T-{}", row.number),
            version: row.version,
            title: row.title,
            description: row.description,
            status: row.status,
            priority: row.priority,
            assignee: row.assignee_id.map(|id| SharedUser {
                id,
                display_name: row.assignee_display_name.unwrap_or_else(|| "Member".to_owned()),
                email: row.assignee_email,
            }),
            created_by: SharedUser {
                id: row.creator_id,
                display_name: row.creator_display_name,
                email: Some(row.creator_email),
            },
            artifact_id: row.artifact_id,
            project_id: row.project_id,
            project_name: row.project_name,
            milestone_id: row.milestone_id,
            milestone_name: row.milestone_name,
            parent_task_id: row.parent_task_id,
            parent_key: row.parent_number.map(|number| format!("T-{number}")),
            child_count: row.child_count,
            open_child_count: row.open_child_count,
            open_blocker_count: row.open_blocker_count,
            blocks_count: row.blocks_count,
            labels: {
                let mut labels: Vec<TaskLabelTag> = serde_json::from_str::<Vec<Value>>(&row.labels_json)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|label| {
                        let text = |key: &str| label[key].as_str().unwrap_or_default().to_owned();
                        task_labels::tag(text("id"), text("name"), text("color"))
                    })
                    .collect();
                labels.sort_by_key(|label| label.name.to_lowercase());
                labels
            },
            due_at: row.due_at,
            completed_at: row.completed_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<ArtifactCommentRow> for ArtifactComment {
    fn from(row: ArtifactCommentRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            artifact_id: row.artifact_id,
            author: SharedUser {
                id: row.author_id,
                display_name: row.author_display_name,
                email: Some(row.author_email),
            },
            body: row.body,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<SavedSearchRow> for SavedSearch {
    fn from(row: SavedSearchRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            name: row.name,
            query: row.query,
            artifact_types: serde_json::from_str(&row.artifact_types_json).unwrap_or_default(),
            languages: serde_json::from_str(&row.languages_json).unwrap_or_default(),
            source_ids: serde_json::from_str(&row.source_ids_json).unwrap_or_default(),
            result_limit: row.result_limit,
            shared: row.shared,
            created_by: SharedUser {
                id: row.creator_id,
                display_name: row.creator_display_name,
                email: Some(row.creator_email),
            },
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<TaskChecklistItemRow> for TaskChecklistItem {
    fn from(row: TaskChecklistItemRow) -> Self {
        Self {
            id: row.id,
            task_id: row.task_id,
            workspace_id: row.workspace_id,
            body: row.body,
            position: row.position,
            completed_at: row.completed_at,
            completed_by: row.completed_by_id.map(|id| SharedUser {
                id,
                display_name: row.completed_by_display_name.unwrap_or_else(|| "Member".to_owned()),
                email: row.completed_by_email,
            }),
            created_by: SharedUser {
                id: row.creator_id,
                display_name: row.creator_display_name,
                email: Some(row.creator_email),
            },
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<ArtifactLifecycleRow> for ArtifactLifecycle {
    fn from(row: ArtifactLifecycleRow) -> Self {
        Self {
            artifact_id: row.artifact_id,
            workspace_id: row.workspace_id,
            status: row.status,
            owner: row.owner_id.map(|id| SharedUser {
                id,
                display_name: row.owner_display_name.unwrap_or_else(|| "Member".to_owned()),
                email: row.owner_email,
            }),
            review_note: row.review_note,
            reviewed_by: row.reviewer_id.map(|id| SharedUser {
                id,
                display_name: row.reviewer_display_name.unwrap_or_else(|| "Member".to_owned()),
                email: row.reviewer_email,
            }),
            reviewed_at: row.reviewed_at,
            superseded_by_artifact_id: row.superseded_by_artifact_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<ArtifactLifecycleEventRow> for ArtifactLifecycleEvent {
    fn from(row: ArtifactLifecycleEventRow) -> Self {
        Self {
            id: row.id,
            artifact_id: row.artifact_id,
            actor: row.actor_id.map(|id| SharedUser {
                id,
                display_name: row.actor_display_name.unwrap_or_else(|| "Member".to_owned()),
                email: row.actor_email,
            }),
            action: row.action,
            detail: row.detail,
            created_at: row.created_at,
        }
    }
}

impl From<SharedNotificationRow> for SharedNotification {
    fn from(row: SharedNotificationRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            notification_type: row.notification_type,
            title: row.title,
            body: row.body,
            href: row.href,
            read_at: row.read_at,
            created_at: row.created_at,
        }
    }
}

impl From<SourceRow> for Source {
    fn from(row: SourceRow) -> Self {
        let metadata = serde_json::from_str(&row.metadata_json).unwrap_or_else(|_| Value::Object(Default::default()));

        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            source_type: source_type_from_db(&row.source_type),
            name: row.name,
            root_uri: row.root_uri,
            last_indexed_at: row.last_indexed_at,
            status: row.status,
            metadata,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<ArtifactSummaryRow> for ArtifactSummary {
    fn from(row: ArtifactSummaryRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            source_id: row.source_id,
            source_name: row.source_name,
            artifact_type: artifact_type_from_db(&row.artifact_type),
            title: row.title,
            path: row.path,
            content_hash: row.content_hash,
            mime_type: row.mime_type,
            language: row.language,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
            updated_at: row.updated_at,
            indexed_at: row.indexed_at,
        }
    }
}

impl ArtifactDetailRow {
    pub(crate) fn summary_row(&self) -> ArtifactSummaryRow {
        ArtifactSummaryRow {
            id: self.id.clone(),
            workspace_id: self.workspace_id.clone(),
            source_id: self.source_id.clone(),
            source_name: self.source_name.clone(),
            artifact_type: self.artifact_type.clone(),
            title: self.title.clone(),
            path: self.path.clone(),
            content_hash: self.content_hash.clone(),
            mime_type: self.mime_type.clone(),
            language: self.language.clone(),
            size_bytes: self.size_bytes,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            indexed_at: self.indexed_at.clone(),
        }
    }
}

impl From<ChunkRow> for Chunk {
    fn from(row: ChunkRow) -> Self {
        let metadata = serde_json::from_str(&row.metadata_json).unwrap_or_else(|_| Value::Object(Default::default()));

        Self {
            id: row.id,
            artifact_id: row.artifact_id,
            workspace_id: row.workspace_id,
            chunk_index: row.chunk_index,
            text: row.text,
            token_count: row.token_count,
            start_line: row.start_line,
            end_line: row.end_line,
            heading_path: row.heading_path,
            content_hash: row.content_hash,
            embedding_status: row.embedding_status,
            metadata,
        }
    }
}

impl From<SymbolRow> for Symbol {
    fn from(row: SymbolRow) -> Self {
        let metadata = serde_json::from_str(&row.metadata_json).unwrap_or_else(|_| Value::Object(Default::default()));
        Self {
            id: row.id,
            artifact_id: row.artifact_id,
            workspace_id: row.workspace_id,
            kind: symbol_kind_from_db(&row.kind),
            name: row.name,
            signature: row.signature,
            start_line: row.start_line,
            end_line: row.end_line,
            metadata,
        }
    }
}

impl From<IndexingJobRow> for IndexingJobStatus {
    fn from(row: IndexingJobRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            source_id: row.source_id,
            kind: row.kind,
            status: row.status,
            stage: row.stage,
            progress_current: row.progress_current,
            progress_total: row.progress_total,
            error_message: row.error_message,
            cancel_requested: row.cancel_requested != 0,
            created_at: row.created_at,
            updated_at: row.updated_at,
            attempts: row.attempts,
            next_attempt_at: row.next_attempt_at,
            artifact_id: row.artifact_id,
        }
    }
}

impl From<SearchResultRow> for SearchResult {
    fn from(row: SearchResultRow) -> Self {
        Self {
            locator: None,
            reasons: Vec::new(),
            copies: Vec::new(),
            more_in_file: 0,
            artifact_id: row.artifact_id,
            chunk_id: row.chunk_id,
            status: None,
            title: row.title,
            path: row.path,
            artifact_type: artifact_type_from_db(&row.artifact_type),
            language: row.language,
            snippet: row.snippet,
            start_line: row.start_line,
            end_line: row.end_line,
            score: row.score,
            source_name: row.source_name,
            match_kind: "keyword".to_owned(),
            commit: None,
            last_author: None,
            last_changed_at: None,
        }
    }
}

impl From<MemoryCardRow> for MemoryCard {
    fn from(row: MemoryCardRow) -> Self {
        let metadata = serde_json::from_str(&row.metadata_json).unwrap_or_else(|_| Value::Object(Default::default()));
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            title: row.title,
            body_markdown: row.body_markdown,
            source: row.source,
            confidence: row.confidence,
            created_at: row.created_at,
            updated_at: row.updated_at,
            metadata,
        }
    }
}

impl From<MemoryCardSummaryRow> for MemoryCardSummary {
    fn from(row: MemoryCardSummaryRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            title: row.title,
            body_excerpt: row.body_excerpt,
            source: row.source,
            evidence_count: row.evidence_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
            needs_review: false,
        }
    }
}

impl From<MemoryEvidenceRow> for MemoryEvidence {
    fn from(row: MemoryEvidenceRow) -> Self {
        let exists = row.artifact_id.is_some();
        Self {
            link_id: row.link_id,
            target_id: row.target_id,
            target_type: row.target_type,
            artifact_id: row.artifact_id,
            chunk_id: row.chunk_id,
            title: row.title,
            path: row.path,
            source_id: row.source_id,
            heading_path: row.heading_path,
            review_status: row.review_status,
            start_line: row.start_line,
            end_line: row.end_line,
            exists,
            commit: row.commit,
        }
    }
}
