//! Checking names and addresses, and the database's words for roles and kinds.

use super::*;

pub(crate) fn validate_folder_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        repomemo_domain::bail_invalid!("Folder name is required.");
    }
    if name.chars().count() > repomemo_domain::limits::SHORT_NAME_CHARS {
        repomemo_domain::bail_invalid!("Folder names must be 80 characters or fewer.");
    }
    if name.contains(['/', '\\']) {
        repomemo_domain::bail_invalid!("Folder names cannot contain slashes.");
    }
    Ok(name)
}

/// Where provider API keys were kept in plain text before encryption at rest.
pub(crate) const PROVIDER_API_KEY_FIELD: &str = "api_key";

/// Where the encrypted provider API key is kept in `metadata_json`.
pub(crate) const PROVIDER_SEALED_API_KEY_FIELD: &str = "api_key_sealed";

pub(crate) fn provider_secret_context(provider_id: &str) -> String {
    format!("provider_settings:{provider_id}:api_key")
}

/// Whether two versions of a provider send requests to the same service.
pub(crate) fn same_provider_endpoint(existing: &ProviderSettings, updated: &ProviderSettings) -> bool {
    let endpoint = |settings: &ProviderSettings| {
        settings
            .base_url
            .as_deref()
            .unwrap_or_default()
            .trim()
            .trim_end_matches('/')
            .to_ascii_lowercase()
    };
    existing.provider_type == updated.provider_type && endpoint(existing) == endpoint(updated)
}

pub(crate) fn normalize_email(value: &str) -> Result<String> {
    let email = value.trim().to_ascii_lowercase();
    if email.len() > 254 || !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        repomemo_domain::bail_invalid!("A valid email address is required.");
    }
    Ok(email)
}

/// A character that changes how text is drawn or read without being seen: any control character, and the
/// bidirectional marks and overrides that make `gpj.exe` look like `exe.jpg` (V0.2.146, review E13).
pub fn is_hidden_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

/// A name a person gave something new: 1 to 120 characters, none of them hidden. Names stored before
/// V0.2.146 are left as they are.
pub(crate) fn require_name(value: &str, field: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > repomemo_domain::limits::NAME_CHARS {
        repomemo_domain::bail_invalid!("{field} must be between 1 and 120 characters.");
    }
    if value.chars().any(is_hidden_character) {
        repomemo_domain::bail_invalid!("{field} must not contain control or text-direction characters.");
    }
    Ok(value.to_owned())
}

/// An organization's description: empty is none, and it is kept short and free of control or text-direction characters.
pub(crate) fn optional_description(value: Option<&str>) -> Result<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.chars().count() > repomemo_domain::limits::NOTE_CHARS {
        repomemo_domain::bail_invalid!("The description must be 500 characters or fewer.");
    }
    if value.chars().any(|c| is_hidden_character(c) && c != '\n') {
        repomemo_domain::bail_invalid!("The description must not contain control or text-direction characters.");
    }
    Ok(Some(value.to_owned()))
}

/// The key of an icon: empty is none, otherwise a short slug (the client owns the set of icons).
pub(crate) fn optional_icon_key(value: Option<&str>) -> Result<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 40
        || !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        repomemo_domain::bail_invalid!("That icon is not valid.");
    }
    Ok(Some(value.to_owned()))
}

/// A title taken from a file name or a pasted text: only the length is checked, as before, because a
/// repository can hold a file name this release would not accept for a person's name.
pub(crate) fn require_title(value: &str, field: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > repomemo_domain::limits::NAME_CHARS {
        repomemo_domain::bail_invalid!("{field} must be between 1 and 120 characters.");
    }
    if value.chars().any(char::is_control) {
        repomemo_domain::bail_invalid!("{field} cannot contain line breaks or other control characters.");
    }
    Ok(value.to_owned())
}

/// The addresses of accounts made for a program (V0.12.179). `.invalid` is reserved, so none can ever receive mail.
pub const SERVICE_ADDRESS_SUFFIX: &str = "@service.invalid";

/// Whether an address is of an account made for a program: it has no password and no browser session.
pub fn is_service_address(email: &str) -> bool {
    email.ends_with(SERVICE_ADDRESS_SUFFIX)
}

/// An address given for a new account, invitation or change: one `@` between two non-empty parts, no
/// white space, control or text-direction characters. Looking an address up stays as lenient as before
/// ([`normalize_email`]), so accounts made earlier still sign in.
pub(crate) fn normalize_new_email(value: &str) -> Result<String> {
    let email = normalize_email(value)?;
    let (local, domain) = email.split_once('@').unwrap_or_default();
    if local.is_empty()
        || domain.is_empty()
        || domain.contains('@')
        || is_service_address(&email)
        || email
            .chars()
            .any(|character| character.is_whitespace() || is_hidden_character(character))
    {
        repomemo_domain::bail_invalid!("A valid email address is required.");
    }
    Ok(email)
}

pub(crate) fn workspace_role_from_db(value: &str) -> Result<WorkspaceRole> {
    match value {
        "owner" => Ok(WorkspaceRole::Owner),
        "admin" => Ok(WorkspaceRole::Admin),
        "member" => Ok(WorkspaceRole::Member),
        "viewer" => Ok(WorkspaceRole::Viewer),
        _ => repomemo_domain::bail_invalid!("Unknown workspace role: {value}"),
    }
}

pub(crate) fn workspace_role_to_db(role: &WorkspaceRole) -> &'static str {
    match role {
        WorkspaceRole::Owner => "owner",
        WorkspaceRole::Admin => "admin",
        WorkspaceRole::Member => "member",
        WorkspaceRole::Viewer => "viewer",
    }
}

pub(crate) fn organization_role_from_db(value: &str) -> Result<OrganizationRole> {
    match value {
        "owner" => Ok(OrganizationRole::Owner),
        "admin" => Ok(OrganizationRole::Admin),
        "member" => Ok(OrganizationRole::Member),
        _ => repomemo_domain::bail_invalid!("Unknown organization role: {value}"),
    }
}

pub(crate) fn organization_role_to_db(role: &OrganizationRole) -> &'static str {
    match role {
        OrganizationRole::Owner => "owner",
        OrganizationRole::Admin => "admin",
        OrganizationRole::Member => "member",
    }
}

pub(crate) fn organization_role_to_workspace_role(role: &OrganizationRole) -> WorkspaceRole {
    match role {
        OrganizationRole::Owner => WorkspaceRole::Owner,
        OrganizationRole::Admin => WorkspaceRole::Admin,
        OrganizationRole::Member => WorkspaceRole::Member,
    }
}

pub(crate) fn source_type_to_db(source_type: &SourceType) -> &'static str {
    match source_type {
        SourceType::Upload => "upload",
        SourceType::Folder => "folder",
        SourceType::GitRepo => "git_repo",
        SourceType::Manual => "manual",
        SourceType::Connector => "connector",
    }
}

pub(crate) fn source_type_from_db(value: &str) -> SourceType {
    match value {
        "folder" => SourceType::Folder,
        "git_repo" => SourceType::GitRepo,
        "manual" => SourceType::Manual,
        "connector" => SourceType::Connector,
        _ => SourceType::Upload,
    }
}

pub(crate) fn artifact_type_to_db(artifact_type: &ArtifactType) -> &'static str {
    match artifact_type {
        ArtifactType::File => "file",
        ArtifactType::MarkdownDoc => "markdown_doc",
        ArtifactType::CodeFile => "code_file",
        ArtifactType::Issue => "issue",
        ArtifactType::Pr => "pr",
        ArtifactType::Decision => "decision",
        ArtifactType::Incident => "incident",
        ArtifactType::Runbook => "runbook",
        ArtifactType::ApiSpec => "api_spec",
        ArtifactType::Note => "note",
        ArtifactType::Image => "image",
        ArtifactType::Repository => "repository",
    }
}

pub(crate) fn artifact_type_from_db(value: &str) -> ArtifactType {
    match value {
        "markdown_doc" => ArtifactType::MarkdownDoc,
        "code_file" => ArtifactType::CodeFile,
        "issue" => ArtifactType::Issue,
        "pr" => ArtifactType::Pr,
        "decision" => ArtifactType::Decision,
        "incident" => ArtifactType::Incident,
        "runbook" => ArtifactType::Runbook,
        "api_spec" => ArtifactType::ApiSpec,
        "note" => ArtifactType::Note,
        "image" => ArtifactType::Image,
        "repository" => ArtifactType::Repository,
        _ => ArtifactType::File,
    }
}

pub(crate) fn symbol_kind_to_db(kind: &SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Function => "function",
        SymbolKind::Class => "class",
        SymbolKind::Method => "method",
        SymbolKind::Interface => "interface",
        SymbolKind::Enum => "enum",
        SymbolKind::Route => "route",
        SymbolKind::Endpoint => "endpoint",
        SymbolKind::Config => "config",
        SymbolKind::Test => "test",
        SymbolKind::Constant => "constant",
        SymbolKind::Variable => "variable",
        SymbolKind::Field => "field",
        SymbolKind::Property => "property",
        SymbolKind::TypeAlias => "type_alias",
    }
}

pub(crate) fn symbol_kind_from_db(value: &str) -> SymbolKind {
    match value {
        "class" => SymbolKind::Class,
        "method" => SymbolKind::Method,
        "interface" => SymbolKind::Interface,
        "enum" => SymbolKind::Enum,
        "route" => SymbolKind::Route,
        "endpoint" => SymbolKind::Endpoint,
        "config" => SymbolKind::Config,
        "test" => SymbolKind::Test,
        "constant" => SymbolKind::Constant,
        "variable" => SymbolKind::Variable,
        "field" => SymbolKind::Field,
        "property" => SymbolKind::Property,
        "type_alias" => SymbolKind::TypeAlias,
        _ => SymbolKind::Function,
    }
}

/// Appends the optional type, language and source filters of a search, for
/// queries that join `artifacts`.
/// The filters every search shares. `folders` is the folder of the request and
/// the ones below it, already resolved (empty: no folder filter).
pub(crate) fn push_search_filters(
    backend: dialect::Backend,
    query: &mut db::Statement,
    request: &SearchRequest,
    folders: &[String],
) {
    // A connector whose source access was lost is never served (V0.8.2).
    query.push(" AND ");
    query.push(NOT_QUARANTINED);
    // Retired evidence is hidden unless a state is asked for by name: an
    // outdated or superseded file must not be served as current.
    query.push(
        " AND COALESCE((SELECT status FROM artifact_lifecycle WHERE artifact_lifecycle.artifact_id = artifacts.id), 'active')",
    );
    if request.lifecycle_statuses.is_empty() {
        query.push(" NOT IN ('outdated', 'superseded')");
    } else {
        query.push(" IN ");
        query.push_list(&request.lifecycle_statuses);
    }
    if !request.artifact_ids.is_empty() {
        query.push(" AND artifacts.id IN ");
        query.push_list(&request.artifact_ids);
    }
    if !folders.is_empty() {
        query.push(" AND artifacts.folder_id IN ");
        query.push_list(folders);
    }
    if let Some(after) = request.modified_after.as_deref().filter(|day| !day.is_empty()) {
        query.push(" AND substr(artifacts.updated_at, 1, 10) >= ");
        query.push_bind(after);
    }
    if let Some(before) = request.modified_before.as_deref().filter(|day| !day.is_empty()) {
        query.push(" AND substr(artifacts.updated_at, 1, 10) <= ");
        query.push_bind(before);
    }
    if let Some(label) = request.label_id.as_deref().filter(|id| !id.is_empty()) {
        query.push(" AND EXISTS (SELECT 1 FROM artifact_labels WHERE artifact_labels.artifact_id = artifacts.id AND artifact_labels.label_id = ");
        query.push_bind(label);
        query.push(")");
    }
    if let Some(name) = request.name.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        let typed = format!("lower({})", query.value(name));
        let named = "lower(artifacts.title || ' ' || artifacts.path)";
        query.push(format!(" AND {} > 0", dialect::position(backend, named, &typed)));
    }
    query.push(match request.has.as_deref() {
        Some("comments") => {
            " AND EXISTS (SELECT 1 FROM artifact_comments WHERE artifact_comments.artifact_id = artifacts.id)"
        }
        Some("tasks") => " AND EXISTS (SELECT 1 FROM workspace_tasks WHERE workspace_tasks.artifact_id = artifacts.id)",
        Some("cards") => {
            " AND EXISTS (SELECT 1 FROM links LEFT JOIN chunks AS cited ON links.to_type = 'chunk' AND cited.id = links.to_id \
             WHERE links.workspace_id = artifacts.workspace_id AND links.from_type = 'memory_card' \
             AND (cited.artifact_id = artifacts.id OR (links.to_type = 'artifact' AND links.to_id = artifacts.id)))"
        }
        _ => "",
    });
    // What the file's own properties say (V0.11.283). A file that names no author or date matches neither.
    if let Some(author) = request.author.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        let named = format!(
            "lower({})",
            dialect::json_text(backend, "artifacts.metadata_json", "$.document.author")
        );
        let typed = format!("lower({})", query.value(author));
        query.push(format!(
            " AND ({} > 0 OR EXISTS (SELECT 1 FROM repo_files WHERE repo_files.artifact_id = artifacts.id \
             AND repo_files.removed_at IS NULL AND {} > 0))",
            dialect::position(backend, &named, &typed),
            dialect::position(backend, "lower(repo_files.last_author)", &typed)
        ));
    }
    let dated = format!(
        " AND COALESCE({}, {})",
        dialect::json_text(backend, "artifacts.metadata_json", "$.document.modified"),
        dialect::json_text(backend, "artifacts.metadata_json", "$.document.created")
    );
    if let Some(after) = request.document_after.as_deref().filter(|day| !day.is_empty()) {
        query.push(&dated);
        query.push(" >= ");
        query.push_bind(after);
    }
    if let Some(before) = request.document_before.as_deref().filter(|day| !day.is_empty()) {
        query.push(&dated);
        query.push(" <= ");
        query.push_bind(before);
    }
    if !request.artifact_types.is_empty() {
        query.push(" AND artifacts.type IN ");
        query.push_list(
            request
                .artifact_types
                .iter()
                .map(|artifact_type| artifact_type_to_db(artifact_type)),
        );
    }
    if !request.languages.is_empty() {
        query.push(" AND artifacts.language IN ");
        query.push_list(&request.languages);
    }
    if !request.source_ids.is_empty() {
        query.push(" AND artifacts.source_id IN ");
        query.push_list(&request.source_ids);
    }
}

pub(crate) fn hash_refresh_token(raw: &str) -> String {
    hex::encode(Sha256::digest(raw.as_bytes()))
}

/// Whether a lookup of one row by id found none (`fetch_one` on a missing row), so a request for an id that does not
/// exist answers 404 instead of a server error.
pub fn is_row_not_found(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .any(|error| matches!(error, sqlx::Error::RowNotFound))
}

/// Whether PostgreSQL gave up on this work only because someone else was writing the same rows; doing it again can succeed.
pub fn is_write_conflict(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .any(db::lost_to_another_writer)
}

/// Whether every connection to the database stayed busy for as long as a request may wait for one.
pub fn is_database_busy(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .any(|error| matches!(error, sqlx::Error::PoolTimedOut))
}

/// Whether PostgreSQL ended a statement because it ran longer than a request may.
pub fn is_statement_timeout(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .any(db::ran_too_long)
}

/// Whether an error is a database uniqueness violation (a duplicate row), as
/// opposed to every other way a statement can fail.
pub fn is_unique_violation(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .any(|error| {
            error
                .as_database_error()
                .is_some_and(|database| database.is_unique_violation())
        })
}
