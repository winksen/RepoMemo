use repomemo_domain::WorkspaceTemplateRef;

use super::*;

/// What a workspace made from a template starts with: the choice to save and the folders to make.
#[derive(Debug, Clone, PartialEq)]
pub struct StarterSetup {
    pub reference: WorkspaceTemplateRef,
    /// For the activity feed: "Created workspace X from the {name} template."
    pub template_name: String,
    /// Folders, each with the names of the folders one level below it.
    pub folders: Vec<(String, Vec<String>)>,
}

/// Inserts one starter folder inside the transaction that makes the workspace, with the checks a folder made by hand
/// has: a name that is valid and not already taken beside it.
async fn insert_starter_folder(
    tx: &mut db::Tx,
    workspace_id: &str,
    parent_id: Option<&str>,
    name: &str,
    created_by: &str,
    created_at: &str,
) -> Result<String> {
    let name = validate_folder_name(name)?;
    let (taken, wanted) = (dialect::ci(tx.backend(), "name"), dialect::ci(tx.backend(), "?3"));
    let duplicates: i64 = tx.query(format!("SELECT COUNT(*) FROM folders WHERE workspace_id = ?1 AND COALESCE(parent_id, '') = COALESCE(?2, '') AND {taken} = {wanted}"))
    .bind(workspace_id)
    .bind(parent_id)
    .bind(name)
    .scalar()
    .await?;
    if duplicates > 0 {
        repomemo_domain::bail_conflict!("A folder with this name already exists here.");
    }
    let id = Uuid::new_v4().to_string();
    tx.query("INSERT INTO folders (id, workspace_id, parent_id, name, created_by, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
        .bind(&id)
        .bind(workspace_id)
        .bind(parent_id)
        .bind(name)
        .bind(created_by)
        .bind(created_at)
        .execute()
        .await?;
    Ok(id)
}

/// Key of the workspace's template in its settings object.
pub(crate) const TEMPLATE_SETTING: &str = "template";

impl StorageEngine {
    pub async fn workspace_exists(&self, workspace_id: &str) -> Result<bool> {
        let exists = self
            .db
            .read(
                r#"
            SELECT COUNT(*)
            FROM workspaces
            WHERE id = ?1
            "#,
            )
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;

        Ok(exists > 0)
    }

    pub async fn create_workspace(&self, name: &str) -> Result<Workspace> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let settings_json = "{}";

        self.db
            .write(
                r#"
            INSERT INTO workspaces (id, name, created_at, updated_at, settings_json)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
            )
            .bind(&id)
            .bind(name.trim())
            .bind(&now)
            .bind(&now)
            .bind(settings_json)
            .execute()
            .await?;

        Ok(Workspace {
            id,
            name: name.trim().to_owned(),
            created_at: now.clone(),
            updated_at: now,
            settings: Value::Object(Default::default()),
        })
    }

    pub async fn list_workspaces(&self) -> Result<Vec<Workspace>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT id, name, created_at, updated_at, settings_json
            FROM workspaces
            ORDER BY updated_at DESC, name ASC, id
            "#,
            )
            .fetch_all_as::<WorkspaceRow>()
            .await?;

        Ok(rows.into_iter().map(Workspace::from).collect())
    }

    pub async fn update_workspace_name(&self, workspace_id: &str, name: &str) -> Result<Workspace> {
        let name = require_name(name, "Workspace name")?;
        let now = Utc::now().to_rfc3339();
        let changed = self
            .db
            .write("UPDATE workspaces SET name = ?1, updated_at = ?2 WHERE id = ?3")
            .bind(&name)
            .bind(&now)
            .bind(workspace_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        let row = self
            .db
            .read("SELECT id, name, created_at, updated_at, settings_json FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .fetch_one_as::<WorkspaceRow>()
            .await?;
        Ok(Workspace::from(row))
    }

    pub async fn delete_workspace(&self, workspace_id: &str) -> Result<()> {
        let changed = self
            .db
            .write("DELETE FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        Ok(())
    }

    /// The workspace's settings object (`{}` when none were saved).
    pub async fn workspace_settings(&self, workspace_id: &str) -> Result<Value> {
        let settings_json = self
            .db
            .read("SELECT settings_json FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .scalar_optional::<String>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("Workspace was not found."))?;
        Ok(serde_json::from_str::<Value>(&settings_json)
            .ok()
            .filter(Value::is_object)
            .unwrap_or_else(|| Value::Object(Default::default())))
    }

    /// Sets one top-level key of the workspace's settings object, keeping the
    /// others. The read and write happen in one transaction.
    pub async fn set_workspace_setting(&self, workspace_id: &str, key: &str, value: Value) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        // Take the write lock first so a concurrent change is not lost.
        tx.query("UPDATE workspaces SET settings_json = settings_json WHERE id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        let settings_json = tx
            .query("SELECT settings_json FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .scalar_optional::<String>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("Workspace was not found."))?;
        let mut settings = serde_json::from_str::<Value>(&settings_json)
            .ok()
            .filter(Value::is_object)
            .unwrap_or_else(|| Value::Object(Default::default()));
        settings[key] = value;
        tx.query("UPDATE workspaces SET settings_json = ?1 WHERE id = ?2")
            .bind(serde_json::to_string(&settings)?)
            .bind(workspace_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(settings)
    }

    /// The template the workspace was given (V0.2.166), or `None` when it has none, or one that is not shaped like a
    /// reference: such a workspace is on `general`.
    pub async fn workspace_template_ref(&self, workspace_id: &str) -> Result<Option<WorkspaceTemplateRef>> {
        let settings = self.workspace_settings(workspace_id).await?;
        Ok(settings
            .get(TEMPLATE_SETTING)
            .and_then(WorkspaceTemplateRef::from_setting))
    }

    /// Saves the workspace's template, or clears it (`None`), keeping the other settings.
    pub async fn set_workspace_template_ref(
        &self,
        workspace_id: &str,
        reference: Option<&WorkspaceTemplateRef>,
    ) -> Result<()> {
        let value = match reference {
            Some(reference) => serde_json::to_value(reference)?,
            None => Value::Null,
        };
        self.set_workspace_setting(workspace_id, TEMPLATE_SETTING, value)
            .await
            .map(|_| ())
    }

    pub async fn create_organization(&self, owner_id: &str, name: &str) -> Result<Organization> {
        self.create_organization_with(owner_id, name, None, None).await
    }

    /// Creates an organization with its optional description and icon key; the creator is its owner.
    pub async fn create_organization_with(
        &self,
        owner_id: &str,
        name: &str,
        description: Option<&str>,
        icon: Option<&str>,
    ) -> Result<Organization> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let name = require_name(name, "Organization name")?;
        let description = optional_description(description)?;
        let icon = optional_icon_key(icon)?;
        let mut tx = self.db.begin().await?;

        tx.query("INSERT INTO organizations (id, name, description, icon, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
            .bind(&id)
            .bind(&name)
            .bind(&description)
            .bind(&icon)
            .bind(&now)
            .bind(&now)
            .execute()
            .await?;
        tx.query(
            "INSERT INTO organization_memberships (organization_id, user_id, role, created_at) VALUES (?1, ?2, 'owner', ?3)",
        )
        .bind(&id)
        .bind(owner_id)
        .bind(&now)
        .execute()
        .await?;
        tx.commit().await?;

        Ok(Organization {
            id,
            name,
            role: OrganizationRole::Owner,
            created_at: now.clone(),
            updated_at: now,
            description,
            icon,
            guest: false,
        })
    }

    /// The organizations a user is a member of, plus, as guests, those where
    /// they only belong to some workspaces, so those workspaces can be found.
    pub async fn list_organizations_for_user(&self, user_id: &str) -> Result<Vec<Organization>> {
        let rows = self.db.read(
            "SELECT id, name, role, created_at, updated_at, description, icon, guest FROM ( \
             SELECT o.id, o.name, m.role, o.created_at, o.updated_at, o.description, o.icon, CAST(0 AS BIGINT) AS guest FROM organizations o INNER JOIN organization_memberships m ON m.organization_id = o.id WHERE m.user_id = ?1 \
             UNION ALL \
             SELECT o.id, o.name, 'member' AS role, o.created_at, o.updated_at, o.description, o.icon, CAST(1 AS BIGINT) AS guest FROM organizations o \
             WHERE EXISTS (SELECT 1 FROM workspace_organizations wo INNER JOIN workspace_memberships wm ON wm.workspace_id = wo.workspace_id WHERE wo.organization_id = o.id AND wm.user_id = ?1 AND (wm.expires_at IS NULL OR wm.expires_at > ?2)) \
             AND NOT EXISTS (SELECT 1 FROM organization_memberships m WHERE m.organization_id = o.id AND m.user_id = ?1) \
             ) AS found ORDER BY name ASC, id",
        )
        .bind(user_id)
        .bind(Utc::now().to_rfc3339())
        .fetch_all_as::<OrganizationRow>()
        .await?;

        Ok(rows.into_iter().map(Organization::from).collect())
    }

    pub async fn organization_role_for_user(
        &self,
        user_id: &str,
        organization_id: &str,
    ) -> Result<Option<OrganizationRole>> {
        let role = self
            .db
            .read("SELECT role FROM organization_memberships WHERE organization_id = ?1 AND user_id = ?2")
            .bind(organization_id)
            .bind(user_id)
            .scalar_optional::<String>()
            .await?;
        role.map(|role| organization_role_from_db(&role)).transpose()
    }

    pub async fn update_organization(&self, organization_id: &str, user_id: &str, name: &str) -> Result<Organization> {
        self.update_organization_profile(organization_id, user_id, name, None, None)
            .await
    }

    /// Renames an organization and, when given, sets its description and icon key (an empty one clears it; `None` leaves it as it is).
    pub async fn update_organization_profile(
        &self,
        organization_id: &str,
        user_id: &str,
        name: &str,
        description: Option<&str>,
        icon: Option<&str>,
    ) -> Result<Organization> {
        let name = require_name(name, "Organization name")?;
        let new_description = optional_description(description)?;
        let new_icon = optional_icon_key(icon)?;
        let now = Utc::now().to_rfc3339();
        let updated = self.db.write(
            "UPDATE organizations SET name = ?1, description = CASE WHEN ?2 = 1 THEN ?3 ELSE description END, icon = CASE WHEN ?4 = 1 THEN ?5 ELSE icon END, updated_at = ?6 WHERE id = ?7",
        )
        .bind(&name)
        .bind(description.is_some())
        .bind(&new_description)
        .bind(icon.is_some())
        .bind(&new_icon)
        .bind(&now)
        .bind(organization_id)
        .execute()
        .await?;
        if updated == 0 {
            repomemo_domain::bail_not_found!("Organization was not found.");
        }
        // A system administrator may rename an organization they are not a
        // member of; they act as its administrator.
        let row = self.db.read(
            "SELECT o.id, o.name, COALESCE(m.role, 'admin') AS role, o.created_at, o.updated_at, o.description, o.icon, CAST(0 AS BIGINT) AS guest FROM organizations o LEFT JOIN organization_memberships m ON m.organization_id = o.id AND m.user_id = ?2 WHERE o.id = ?1",
        )
        .bind(organization_id)
        .bind(user_id)
        .fetch_one_as::<OrganizationRow>()
        .await?;
        Ok(row.into())
    }

    pub async fn list_organization_members(&self, organization_id: &str) -> Result<Vec<OrganizationMember>> {
        let rows = self.db.read(
            "SELECT u.id, u.email, u.display_name, m.role, m.created_at FROM organization_memberships m INNER JOIN users u ON u.id = m.user_id WHERE m.organization_id = ?1 ORDER BY CASE m.role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 ELSE 2 END, u.display_name ASC, u.id",
        )
        .bind(organization_id)
        .fetch_all_as::<OrganizationMemberRow>()
        .await?;
        rows.into_iter().map(OrganizationMember::try_from).collect()
    }

    pub async fn upsert_organization_member(
        &self,
        organization_id: &str,
        email: &str,
        role: OrganizationRole,
    ) -> Result<OrganizationMember> {
        if matches!(role, OrganizationRole::Owner) {
            repomemo_domain::bail_invalid!(
                "The owner role cannot be assigned through organization membership management."
            );
        }
        let user = self
            .find_user_by_email(email)
            .await?
            .ok_or_else(|| repomemo_domain::invalid!("No RepoMemo account exists for this email address."))?;
        if self.is_deactivated(&user.id).await? {
            repomemo_domain::bail_invalid!("This account is deactivated. Ask a system administrator to reactivate it.");
        }
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let organization_exists = tx
            .query("SELECT COUNT(*) FROM organizations WHERE id = ?1")
            .bind(organization_id)
            .scalar::<i64>()
            .await?;
        if organization_exists == 0 {
            repomemo_domain::bail_not_found!("Organization was not found.");
        }
        let current = tx
            .query("SELECT role FROM organization_memberships WHERE organization_id = ?1 AND user_id = ?2")
            .bind(organization_id)
            .bind(&user.id)
            .scalar_optional::<String>()
            .await?;
        if current.as_deref() == Some("owner") {
            repomemo_domain::bail_invalid!(
                "The owner role stays with the organization owner; it cannot be changed through membership management."
            );
        }
        tx.query("INSERT INTO organization_memberships (organization_id, user_id, role, created_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(organization_id, user_id) DO UPDATE SET role = excluded.role")
            .bind(organization_id)
            .bind(&user.id)
            .bind(organization_role_to_db(&role))
            .bind(&now)
            .execute()
            .await?;
        // The organization role sets the role in the workspaces whose access came from the
        // organization: it never takes a workspace away from its owner, does not undo a role a
        // workspace set itself (`origin = 'direct'`), and does not bring back a person a
        // workspace administrator removed (V0.2.142, review E9).
        tx.query("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at, origin) SELECT wo.workspace_id, ?1, CASE ?2 WHEN 'admin' THEN 'admin' ELSE 'member' END, ?3, ?3, 'organization' FROM workspace_organizations wo WHERE wo.organization_id = ?4 AND wo.access_policy = 'shared' AND NOT EXISTS (SELECT 1 FROM workspace_membership_removals r WHERE r.workspace_id = wo.workspace_id AND r.user_id = ?1) ON CONFLICT(workspace_id, user_id) DO UPDATE SET role = excluded.role, updated_at = excluded.updated_at WHERE workspace_memberships.origin = 'organization' AND workspace_memberships.role <> 'owner'")
            .bind(&user.id)
            .bind(organization_role_to_db(&role))
            .bind(&now)
            .bind(organization_id)
            .execute()
            .await?;
        tx.commit().await?;
        self.list_organization_members(organization_id)
            .await?
            .into_iter()
            .find(|member| member.user.id == user.id)
            .ok_or_else(|| anyhow::anyhow!("Organization member could not be loaded."))
    }

    pub async fn remove_organization_member(&self, organization_id: &str, user_id: &str) -> Result<()> {
        let role = self.organization_role_for_user(user_id, organization_id).await?;
        if matches!(role, Some(OrganizationRole::Owner)) {
            repomemo_domain::bail_invalid!("The organization owner cannot be removed.");
        }
        // Someone who still owns a workspace of the organization cannot leave
        // it: the workspace would be left with nobody in charge (review N8).
        let owned = self
            .db
            .read(
                "SELECT w.name FROM workspace_memberships wm \
             JOIN workspace_organizations wo ON wo.workspace_id = wm.workspace_id \
             JOIN workspaces w ON w.id = wm.workspace_id \
             WHERE wo.organization_id = ?1 AND wm.user_id = ?2 AND wm.role = 'owner' ORDER BY w.name, w.id",
            )
            .bind(organization_id)
            .bind(user_id)
            .scalar_all::<String>()
            .await?;
        if !owned.is_empty() {
            repomemo_domain::bail_conflict!(
                "This person still owns {}. Transfer ownership to someone else first.",
                owned.join(", ")
            );
        }
        let mut tx = self.db.begin().await?;
        let deleted = tx
            .query("DELETE FROM organization_memberships WHERE organization_id = ?1 AND user_id = ?2")
            .bind(organization_id)
            .bind(user_id)
            .execute()
            .await?;
        if deleted == 0 {
            repomemo_domain::bail_not_found!("Organization membership was not found.");
        }
        tx.query("DELETE FROM workspace_memberships WHERE user_id = ?1 AND workspace_id IN (SELECT workspace_id FROM workspace_organizations WHERE organization_id = ?2)")
            .bind(user_id)
            .bind(organization_id)
            .execute()
            .await?;
        // Someone who leaves the organization starts afresh if they return.
        tx.query("DELETE FROM workspace_membership_removals WHERE user_id = ?1 AND workspace_id IN (SELECT workspace_id FROM workspace_organizations WHERE organization_id = ?2)")
            .bind(user_id)
            .bind(organization_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Hands a workspace to another member: they become its owner and the
    /// previous owner stays on as an administrator. Someone of the workspace's
    /// organization who has no workspace role yet may receive it too.
    pub async fn transfer_workspace_ownership(&self, workspace_id: &str, new_owner_id: &str) -> Result<SharedUser> {
        let Some(user) = self.find_user(new_owner_id).await? else {
            repomemo_domain::bail_not_found!("User was not found.");
        };
        let has_role = self
            .workspace_role_for_user(new_owner_id, workspace_id)
            .await?
            .is_some();
        if !has_role && !self.user_in_workspace_organization(new_owner_id, workspace_id).await? {
            repomemo_domain::bail_invalid!("The new owner must be a member of this workspace or its organization.");
        }
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        tx.query(
            "UPDATE workspace_memberships SET role = 'admin', updated_at = ?2 WHERE workspace_id = ?1 AND role = 'owner'",
        )
        .bind(workspace_id)
        .bind(&now)
        .execute()
        .await?;
        tx.query(
            r#"INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at)
               VALUES (?1, ?2, 'owner', ?3, ?3)
               ON CONFLICT(workspace_id, user_id) DO UPDATE SET role = 'owner', updated_at = excluded.updated_at"#,
        )
        .bind(workspace_id)
        .bind(new_owner_id)
        .bind(&now)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(user)
    }

    /// Hands an organization to another of its members; the previous owner
    /// stays on as an administrator.
    pub async fn transfer_organization_ownership(
        &self,
        organization_id: &str,
        new_owner_id: &str,
    ) -> Result<SharedUser> {
        let Some(user) = self.find_user(new_owner_id).await? else {
            repomemo_domain::bail_not_found!("User was not found.");
        };
        if !self.user_belongs_to_organization(new_owner_id, organization_id).await? {
            repomemo_domain::bail_invalid!("The new owner must be a member of this organization.");
        }
        let mut tx = self.db.begin().await?;
        tx.query("UPDATE organization_memberships SET role = 'admin' WHERE organization_id = ?1 AND role = 'owner'")
            .bind(organization_id)
            .execute()
            .await?;
        tx.query("UPDATE organization_memberships SET role = 'owner' WHERE organization_id = ?1 AND user_id = ?2")
            .bind(organization_id)
            .bind(new_owner_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(user)
    }

    /// Whether the user is a member of the organization the workspace belongs to.
    pub async fn user_in_workspace_organization(&self, user_id: &str, workspace_id: &str) -> Result<bool> {
        Ok(self.db.read(
            "SELECT COUNT(*) FROM organization_memberships om INNER JOIN workspace_organizations wo ON wo.organization_id = om.organization_id WHERE wo.workspace_id = ?1 AND om.user_id = ?2",
        )
        .bind(workspace_id)
        .bind(user_id)
        .scalar::<i64>()
        .await?
            > 0)
    }

    pub async fn user_belongs_to_organization(&self, user_id: &str, organization_id: &str) -> Result<bool> {
        let count = self
            .db
            .read("SELECT COUNT(*) FROM organization_memberships WHERE organization_id = ?1 AND user_id = ?2")
            .bind(organization_id)
            .bind(user_id)
            .scalar::<i64>()
            .await?;
        Ok(count > 0)
    }

    /// Fails unless `creator_id` may create workspaces in the organization:
    /// owners and administrators, and system administrators anywhere.
    pub(crate) async fn require_workspace_creator(
        &self,
        creator_id: &str,
        organization_id: &str,
    ) -> Result<OrganizationRole> {
        let membership = self.organization_role_for_user(creator_id, organization_id).await?;
        let is_system_admin = self
            .user_access(creator_id)
            .await?
            .is_some_and(|access| access.is_system_admin);
        // System administrators act as administrators of every organization.
        let creator_role = match membership {
            Some(OrganizationRole::Owner) => OrganizationRole::Owner,
            Some(_) | None if is_system_admin => {
                if !self.organization_exists(organization_id).await? {
                    repomemo_domain::bail_not_found!("Organization was not found.");
                }
                OrganizationRole::Admin
            }
            Some(role) => role,
            None => repomemo_domain::bail_forbidden!("User is not a member of this organization."),
        };
        if matches!(creator_role, OrganizationRole::Member) {
            repomemo_domain::bail_forbidden!("Only organization owners and admins can create workspaces.");
        }
        Ok(creator_role)
    }

    pub async fn create_shared_workspace(
        &self,
        creator_id: &str,
        organization_id: &str,
        name: &str,
    ) -> Result<SharedWorkspace> {
        self.create_shared_workspace_from(creator_id, organization_id, name, None)
            .await
    }

    /// Creates a workspace that starts with a template (V0.2.168): its choice saved in the settings and its starter
    /// folders made, all in the transaction that makes the workspace, so a folder that cannot be made leaves no
    /// workspace behind.
    pub async fn create_shared_workspace_from(
        &self,
        creator_id: &str,
        organization_id: &str,
        name: &str,
        setup: Option<&StarterSetup>,
    ) -> Result<SharedWorkspace> {
        self.create_shared_workspace_with_policy(creator_id, organization_id, name, setup, false)
            .await
    }

    /// A `restricted` workspace starts with its creator alone, as its owner; nobody is enrolled because of an
    /// organization role, now or when people join the organization later.
    pub async fn create_shared_workspace_with_policy(
        &self,
        creator_id: &str,
        organization_id: &str,
        name: &str,
        setup: Option<&StarterSetup>,
        restricted: bool,
    ) -> Result<SharedWorkspace> {
        let creator_role = self.require_workspace_creator(creator_id, organization_id).await?;
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let name = require_name(name, "Workspace name")?;
        let settings = match setup {
            Some(setup) => serde_json::json!({ TEMPLATE_SETTING: serde_json::to_value(&setup.reference)? }),
            None => Value::Object(Default::default()),
        };
        let mut tx = self.db.begin().await?;

        tx.query(
            "INSERT INTO workspaces (id, name, created_at, updated_at, settings_json) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(&id)
        .bind(&name)
        .bind(&now)
        .bind(&now)
        .bind(serde_json::to_string(&settings)?)
        .execute()
        .await?;
        if let Some(setup) = setup {
            for (folder, children) in &setup.folders {
                let parent = insert_starter_folder(&mut tx, &id, None, folder, creator_id, &now).await?;
                for child in children {
                    insert_starter_folder(&mut tx, &id, Some(&parent), child, creator_id, &now).await?;
                }
            }
        }
        tx.query(
            "INSERT INTO workspace_organizations (workspace_id, organization_id, access_policy) VALUES (?1, ?2, ?3)",
        )
        .bind(&id)
        .bind(organization_id)
        .bind(if restricted { "restricted" } else { "shared" })
        .execute()
        .await?;
        if restricted {
            tx.query("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at, origin) VALUES (?1, ?2, 'owner', ?3, ?3, 'direct')")
                .bind(&id)
                .bind(creator_id)
                .bind(&now)
                .execute()
                .await?;
        } else {
            tx.query("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at, origin) SELECT ?1, om.user_id, CASE om.role WHEN 'owner' THEN 'owner' WHEN 'admin' THEN 'admin' ELSE 'member' END, ?2, ?2, 'organization' FROM organization_memberships om WHERE om.organization_id = ?3")
                .bind(&id)
                .bind(&now)
                .bind(organization_id)
                .execute()
                .await?;
        }
        tx.query("INSERT INTO workspace_activity (id, workspace_id, actor_user_id, action, subject_type, subject_id, summary, created_at) VALUES (?1, ?2, ?3, 'workspace_created', 'workspace', ?2, ?4, ?5)")
            .bind(Uuid::new_v4().to_string())
            .bind(&id)
            .bind(creator_id)
            .bind(match setup {
                Some(setup) => format!("Created workspace {name} from the {} template.", setup.template_name),
                None => format!("Created workspace {name}."),
            })
            .bind(&now)
            .execute()
            .await?;
        tx.commit().await?;

        Ok(SharedWorkspace {
            workspace: Workspace {
                id,
                name,
                created_at: now.clone(),
                updated_at: now,
                settings,
            },
            organization_id: organization_id.to_owned(),
            role: if restricted {
                WorkspaceRole::Owner
            } else {
                organization_role_to_workspace_role(&creator_role)
            },
        })
    }

    /// Everyone who holds a membership of the workspace, with where it came from: set directly, following an
    /// organization role (and the provider group behind that organization role, if any), or granted by a provider
    /// group mapping. Full system administrators, who can open every workspace without a membership, are listed apart.
    pub async fn workspace_effective_access(&self, workspace_id: &str) -> Result<Value> {
        type Row = (
            String,
            Option<String>,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
        );
        let rows: Vec<Row> = self.db.read(
            "SELECT u.id, u.email, u.display_name, wm.role, wm.origin, g.group_name, og.group_name \
             FROM workspace_memberships wm \
             JOIN users u ON u.id = wm.user_id \
             LEFT JOIN identity_group_grants g ON g.user_id = wm.user_id AND g.scope = 'workspace' AND g.target_id = wm.workspace_id AND g.role = wm.role \
             LEFT JOIN workspace_organizations wo ON wo.workspace_id = wm.workspace_id \
             LEFT JOIN identity_group_grants og ON og.user_id = wm.user_id AND og.scope = 'organization' AND og.target_id = wo.organization_id \
             WHERE wm.workspace_id = ?1 AND u.deactivated_at IS NULL \
             ORDER BY CASE wm.role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 WHEN 'member' THEN 2 ELSE 3 END, u.display_name, u.id",
        )
        .bind(workspace_id)
        .fetch_all_as()
        .await?;
        let members: Vec<Value> = rows
            .into_iter()
            .map(|(id, email, name, role, origin, group, org_group)| {
                let (origin, via) = match (group, origin.as_str(), org_group) {
                    (Some(group), _, _) => ("group", Some(group)),
                    (None, "organization", via) => ("organization", via),
                    _ => ("direct", None),
                };
                serde_json::json!({"user_id":id,"email":email,"display_name":name,"role":role,"origin":origin,"via_group":via})
            })
            .collect();
        let administrators: Vec<(String, Option<String>)> = self.db.read(
            "SELECT display_name, email FROM users WHERE is_system_admin = 1 AND deactivated_at IS NULL AND id NOT IN (SELECT user_id FROM workspace_memberships WHERE workspace_id = ?1) ORDER BY display_name, id",
        )
        .bind(workspace_id)
        .fetch_all_as()
        .await?;
        Ok(serde_json::json!({
            "members": members,
            "system_administrators": administrators.into_iter().map(|(n, e)| serde_json::json!({"display_name":n,"email":e})).collect::<Vec<_>>(),
        }))
    }

    /// What a policy change would do, without doing it. Nobody is ever added or removed by the change itself.
    pub async fn preview_workspace_access_policy(&self, workspace_id: &str, restricted: bool) -> Result<Value> {
        let following: Vec<(String,)> = self.db.read(
            "SELECT COALESCE(u.email, u.display_name) FROM workspace_memberships wm JOIN users u ON u.id = wm.user_id WHERE wm.workspace_id = ?1 AND wm.origin = 'organization' ORDER BY 1",
        )
        .bind(workspace_id)
        .fetch_all_as()
        .await?;
        let waiting: i64 = self.db.read(
            "SELECT COUNT(*) FROM organization_memberships om JOIN workspace_organizations wo ON wo.organization_id = om.organization_id WHERE wo.workspace_id = ?1 AND om.user_id NOT IN (SELECT user_id FROM workspace_memberships WHERE workspace_id = ?1)",
        )
        .bind(workspace_id)
        .scalar()
        .await?;
        Ok(if restricted {
            serde_json::json!({"added":0,"removed":0,"become_direct":following.len(),"people":following.into_iter().map(|p| p.0).collect::<Vec<_>>()})
        } else {
            serde_json::json!({"added":0,"removed":0,"become_direct":0,"people":Vec::<String>::new(),"organization_members_not_added":waiting})
        })
    }

    /// The guests of a workspace (members who are not in its organization), with their end date, expired or not.
    pub async fn list_workspace_guests(&self, workspace_id: &str) -> Result<Vec<Value>> {
        type Row = (String, Option<String>, String, String, Option<String>);
        let rows: Vec<Row> = self.db.read(
            "SELECT u.id, u.email, u.display_name, wm.role, wm.expires_at FROM workspace_memberships wm \
             JOIN users u ON u.id = wm.user_id \
             JOIN workspace_organizations wo ON wo.workspace_id = wm.workspace_id \
             WHERE wm.workspace_id = ?1 AND u.deactivated_at IS NULL \
               AND NOT EXISTS (SELECT 1 FROM organization_memberships om WHERE om.organization_id = wo.organization_id AND om.user_id = wm.user_id) \
             ORDER BY u.display_name, u.id",
        )
        .bind(workspace_id)
        .fetch_all_as()
        .await?;
        let now = Utc::now().to_rfc3339();
        Ok(rows
            .into_iter()
            .map(|(id, email, name, role, expires_at)| {
                let expired = expires_at.as_deref().is_some_and(|at| at <= now.as_str());
                serde_json::json!({"user_id":id,"email":email,"display_name":name,"role":role,"expires_at":expires_at,"expired":expired})
            })
            .collect())
    }

    /// Gives a guest an end date, renews it, or (with `None`) removes it. Only a guest can have one: someone in the
    /// workspace's organization, or its owner, does not expire. The end must be in the future and within a year.
    pub async fn set_guest_expiry(&self, workspace_id: &str, user_id: &str, expires_at: Option<&str>) -> Result<bool> {
        let now = Utc::now();
        if let Some(at) = expires_at {
            let at = chrono::DateTime::parse_from_rfc3339(at)
                .map_err(|_| repomemo_domain::invalid!("Enter a valid end date."))?
                .with_timezone(&Utc);
            if at <= now || at > now + chrono::Duration::days(366) {
                repomemo_domain::bail_invalid!("The end date must be in the future and within a year.");
            }
        }
        let mut tx = self.db.begin().await?;
        let row: Option<(String, Option<String>, bool)> = tx.query(
            "SELECT wm.role, wm.expires_at, CAST(CASE WHEN EXISTS (SELECT 1 FROM workspace_organizations wo JOIN organization_memberships om ON om.organization_id = wo.organization_id WHERE wo.workspace_id = wm.workspace_id AND om.user_id = wm.user_id) THEN 1 ELSE 0 END AS BIGINT) FROM workspace_memberships wm WHERE wm.workspace_id = ?1 AND wm.user_id = ?2",
        )
        .bind(workspace_id)
        .bind(user_id)
        .fetch_optional_as()
        .await?;
        let Some((role, previous, in_organization)) = row else {
            repomemo_domain::bail_not_found!("That person is not in this workspace.");
        };
        if in_organization || role == "owner" {
            repomemo_domain::bail_invalid!("Only guests, people outside the organization, can have an end date.");
        }
        tx.query("UPDATE workspace_memberships SET expires_at = ?1, expiry_noted_at = NULL, updated_at = ?2 WHERE workspace_id = ?3 AND user_id = ?4")
            .bind(expires_at)
            .bind(now.to_rfc3339())
            .bind(workspace_id)
            .bind(user_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(previous.is_some())
    }

    /// Writes the end of each guest membership that has passed to the audit trail, once. Access itself ends at the
    /// date whether or not this has run. Returns how many were recorded.
    pub async fn record_expired_guests(&self) -> Result<usize> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let rows: Vec<(String, String)> = tx.query(
            "SELECT workspace_id, user_id FROM workspace_memberships WHERE expires_at IS NOT NULL AND expires_at <= ?1 AND expiry_noted_at IS NULL ORDER BY workspace_id, user_id",
        )
        .bind(&now)
        .fetch_all_as()
        .await?;
        for (workspace, user) in &rows {
            tx.query("UPDATE workspace_memberships SET expiry_noted_at = ?1 WHERE workspace_id = ?2 AND user_id = ?3")
                .bind(&now)
                .bind(workspace)
                .bind(user)
                .execute()
                .await?;
            tx.query("INSERT INTO system_audit_events (id, created_at, actor_user_id, action, detail) VALUES (?1, ?2, NULL, 'guest_access_expired', ?3)")
                .bind(Uuid::new_v4().to_string())
                .bind(&now)
                .bind(format!("Guest access of user {user} to workspace {workspace} ended at its end date"))
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(rows.len())
    }

    /// When a person's access to a workspace ends, if it has an end date.
    pub async fn membership_expiry(&self, user_id: &str, workspace_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT expires_at FROM workspace_memberships WHERE workspace_id = ?1 AND user_id = ?2")
            .bind(workspace_id)
            .bind(user_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten())
    }

    /// `shared` or `restricted`; None when the workspace does not exist.
    pub async fn workspace_access_policy(&self, workspace_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT access_policy FROM workspace_organizations WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar_optional()
            .await?)
    }

    /// Changes who joins by default. Neither direction adds or removes anyone. Turning `restricted` on turns the
    /// memberships that followed an organization role into the workspace's own, so a later organization role change
    /// does not silently alter them; turning it off adds nobody who is already in the organization.
    pub async fn set_workspace_access_policy(&self, workspace_id: &str, restricted: bool) -> Result<bool> {
        let mut tx = self.db.begin().await?;
        let previous: Option<String> = tx
            .query("SELECT access_policy FROM workspace_organizations WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar_optional()
            .await?;
        let Some(previous) = previous else {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        };
        let wanted = if restricted { "restricted" } else { "shared" };
        if previous == wanted {
            return Ok(false);
        }
        tx.query("UPDATE workspace_organizations SET access_policy = ?1 WHERE workspace_id = ?2")
            .bind(wanted)
            .bind(workspace_id)
            .execute()
            .await?;
        if restricted {
            tx.query("UPDATE workspace_memberships SET origin = 'direct' WHERE workspace_id = ?1 AND origin = 'organization'")
                .bind(workspace_id)
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    pub async fn list_shared_workspaces_for_user(&self, user_id: &str) -> Result<Vec<SharedWorkspace>> {
        let rows = self.db.read(
            "SELECT w.id, w.name, w.created_at, w.updated_at, w.settings_json, wo.organization_id, wm.role FROM workspaces w INNER JOIN workspace_organizations wo ON wo.workspace_id = w.id INNER JOIN workspace_memberships wm ON wm.workspace_id = w.id WHERE wm.user_id = ?1 AND (wm.expires_at IS NULL OR wm.expires_at > ?2) ORDER BY w.updated_at DESC, w.name ASC, w.id",
        )
        .bind(user_id)
        .bind(Utc::now().to_rfc3339())
        .fetch_all_as::<SharedWorkspaceRow>()
        .await?;

        rows.into_iter().map(SharedWorkspace::try_from).collect()
    }

    pub async fn workspace_memberships_for_user(&self, user_id: &str) -> Result<Vec<WorkspaceMembership>> {
        let rows = self.db.read(
            "SELECT workspace_id, role FROM workspace_memberships wm WHERE user_id = ?1 AND (wm.expires_at IS NULL OR wm.expires_at > ?2) ORDER BY workspace_id",
        )
        .bind(user_id)
        .bind(Utc::now().to_rfc3339())
        .fetch_all_as::<(String, String)>()
        .await?;
        rows.into_iter()
            .map(|(workspace_id, role)| {
                Ok(WorkspaceMembership {
                    workspace_id,
                    role: workspace_role_from_db(&role)?,
                })
            })
            .collect()
    }

    pub async fn workspace_role_for_user(&self, user_id: &str, workspace_id: &str) -> Result<Option<WorkspaceRole>> {
        let role = self.db.read(
            "SELECT role FROM workspace_memberships wm WHERE workspace_id = ?1 AND user_id = ?2 AND (wm.expires_at IS NULL OR wm.expires_at > ?3)",
        )
        .bind(workspace_id)
        .bind(user_id)
        .bind(Utc::now().to_rfc3339())
        .scalar_optional::<String>()
        .await?;
        role.map(|role| workspace_role_from_db(&role)).transpose()
    }

    pub async fn list_workspace_members(&self, workspace_id: &str) -> Result<Vec<WorkspaceMember>> {
        let rows = self.db.read(
            "SELECT u.id, u.email, u.display_name, wm.role, wm.created_at, wm.updated_at FROM workspace_memberships wm INNER JOIN users u ON u.id = wm.user_id WHERE wm.workspace_id = ?1 AND (wm.expires_at IS NULL OR wm.expires_at > ?2) ORDER BY CASE wm.role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 WHEN 'member' THEN 2 ELSE 3 END, u.display_name ASC, u.id",
        )
        .bind(workspace_id)
        .bind(Utc::now().to_rfc3339())
        .fetch_all_as::<WorkspaceMemberRow>()
        .await?;
        rows.into_iter().map(WorkspaceMember::try_from).collect()
    }

    pub async fn upsert_workspace_member(
        &self,
        workspace_id: &str,
        email: &str,
        role: WorkspaceRole,
    ) -> Result<WorkspaceMember> {
        if matches!(role, WorkspaceRole::Owner) {
            repomemo_domain::bail_invalid!("The owner role cannot be assigned through membership management.");
        }
        let user = self
            .find_user_by_email(email)
            .await?
            .ok_or_else(|| repomemo_domain::invalid!("No RepoMemo account exists for this email address."))?;
        if self.is_deactivated(&user.id).await? {
            repomemo_domain::bail_invalid!("This account is deactivated. Ask a system administrator to reactivate it.");
        }
        // Membership of one workspace is just that: the person does not join
        // the organization, so nothing flows to its other workspaces (they
        // see the organization as a guest). Organization membership, which
        // does flow, is granted by organization administrators only.
        if !self.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        // Not even the owner may change their own role here: a workspace
        // without an owner can no longer be renamed or deleted.
        if matches!(
            self.workspace_role_for_user(&user.id, workspace_id).await?,
            Some(WorkspaceRole::Owner)
        ) {
            repomemo_domain::bail_invalid!(
                "The owner role stays with the workspace owner; it cannot be changed through membership management."
            );
        }
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        // A role set here is the workspace's own: an organization role change leaves it alone.
        tx.query("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at, origin) VALUES (?1, ?2, ?3, ?4, ?5, 'direct') ON CONFLICT(workspace_id, user_id) DO UPDATE SET role = excluded.role, updated_at = excluded.updated_at, origin = 'direct'")
            .bind(workspace_id)
            .bind(&user.id)
            .bind(workspace_role_to_db(&role))
            .bind(&now)
            .bind(&now)
            .execute()
            .await?;
        tx.query("DELETE FROM workspace_membership_removals WHERE workspace_id = ?1 AND user_id = ?2")
            .bind(workspace_id)
            .bind(&user.id)
            .execute()
            .await?;
        tx.commit().await?;
        self.list_workspace_members(workspace_id)
            .await?
            .into_iter()
            .find(|member| member.user.id == user.id)
            .ok_or_else(|| anyhow::anyhow!("Workspace member could not be loaded."))
    }

    pub async fn remove_workspace_member(&self, workspace_id: &str, user_id: &str) -> Result<()> {
        let role = self.workspace_role_for_user(user_id, workspace_id).await?;
        if matches!(role, Some(WorkspaceRole::Owner)) {
            repomemo_domain::bail_invalid!("The workspace owner cannot be removed.");
        }
        let mut tx = self.db.begin().await?;
        let result = tx
            .query("DELETE FROM workspace_memberships WHERE workspace_id = ?1 AND user_id = ?2")
            .bind(workspace_id)
            .bind(user_id)
            .execute()
            .await?;
        if result == 0 {
            repomemo_domain::bail_not_found!("Workspace membership was not found.");
        }
        // A member of the workspace's organization comes back with the next organization role
        // change unless this removal is remembered (V0.2.142, review E9).
        tx.query("INSERT INTO workspace_membership_removals (workspace_id, user_id, removed_at) SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM organization_memberships om JOIN workspace_organizations wo ON wo.organization_id = om.organization_id WHERE wo.workspace_id = ?1 AND om.user_id = ?2) ON CONFLICT (workspace_id, user_id) DO UPDATE SET removed_at = excluded.removed_at")
            .bind(workspace_id)
            .bind(user_id)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn an_organization_and_its_workspaces_keep_the_right_people(storage) {
            let owner = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
            let ana = storage.create_user("ana@example.com", "Ana", "hash").await.unwrap();
            let bob = storage.create_user("bob@example.com", "Bob", "hash").await.unwrap();
            let organization = storage
                .create_organization_with(&owner.id, "Atlas", Some("Maps"), None)
                .await
                .unwrap();
            storage.create_organization(&ana.id, "Borealis").await.unwrap();
            assert!(storage.organization_exists(&organization.id).await.unwrap());

            // The profile: an untouched field stays, an empty one is cleared.
            let renamed = storage.update_organization(&organization.id, &owner.id, "Atlas 2").await.unwrap();
            assert_eq!((renamed.name.as_str(), renamed.description.as_deref()), ("Atlas 2", Some("Maps")));
            assert!(matches!(renamed.role, OrganizationRole::Owner));
            let cleared = storage
                .update_organization_profile(&organization.id, &bob.id, "Atlas", Some(""), None)
                .await
                .unwrap();
            assert_eq!(cleared.description, None);
            assert!(matches!(cleared.role, OrganizationRole::Admin));
            assert!(storage.update_organization("missing", &owner.id, "X").await.is_err());

            // A shared workspace enrols the organization, a restricted one its creator only.
            storage
                .upsert_organization_member(&organization.id, "ana@example.com", OrganizationRole::Admin)
                .await
                .unwrap();
            let shared = storage.create_shared_workspace(&owner.id, &organization.id, "Shared").await.unwrap().workspace.id;
            let closed = storage
                .create_shared_workspace_with_policy(&ana.id, &organization.id, "Closed", None, true)
                .await
                .unwrap()
                .workspace
                .id;
            storage
                .upsert_organization_member(&organization.id, "bob@example.com", OrganizationRole::Member)
                .await
                .unwrap();
            assert!(storage.create_shared_workspace(&bob.id, &organization.id, "No").await.is_err());
            let names = |members: Vec<WorkspaceMember>| members.into_iter().map(|m| m.user.display_name).collect::<Vec<_>>();
            assert_eq!(names(storage.list_workspace_members(&shared).await.unwrap()), ["Owner", "Ana", "Bob"]);
            assert_eq!(names(storage.list_workspace_members(&closed).await.unwrap()), ["Ana"]);
            assert_eq!(storage.list_organization_members(&organization.id).await.unwrap().len(), 3);
            assert_eq!(storage.workspace_memberships_for_user(&ana.id).await.unwrap().len(), 2);
            assert_eq!(storage.list_shared_workspaces_for_user(&bob.id).await.unwrap().len(), 1);
            let organizations = storage.list_organizations_for_user(&ana.id).await.unwrap();
            assert_eq!(organizations.iter().map(|o| (o.name.as_str(), o.guest)).collect::<Vec<_>>(), [("Atlas", false), ("Borealis", false)]);
            assert_eq!(storage.list_organizations_for_system_admin(&owner.id).await.unwrap().len(), 2);
            assert_eq!(storage.list_shared_workspaces_for_system_admin(&owner.id).await.unwrap().len(), 2);

            // Who is there and why, and what closing the workspace would do.
            let access = storage.workspace_effective_access(&shared).await.unwrap();
            assert_eq!(access["members"].as_array().unwrap().len(), 3);
            assert_eq!(access["members"][2]["origin"], "organization");
            let preview = storage.preview_workspace_access_policy(&shared, true).await.unwrap();
            assert_eq!(preview["become_direct"], 3);
            let preview = storage.preview_workspace_access_policy(&closed, false).await.unwrap();
            assert_eq!(preview["organization_members_not_added"], 2);
            assert!(storage.set_workspace_access_policy(&shared, true).await.unwrap());
            assert!(!storage.set_workspace_access_policy(&shared, true).await.unwrap());
            assert_eq!(storage.workspace_access_policy(&shared).await.unwrap().as_deref(), Some("restricted"));
            assert_eq!(storage.workspace_access_policy("missing").await.unwrap(), None);
            storage.set_workspace_access_policy(&shared, false).await.unwrap();

            // A person removed from one workspace does not come back with the next organization role change.
            storage.remove_workspace_member(&shared, &bob.id).await.unwrap();
            assert!(storage.remove_workspace_member(&shared, &bob.id).await.is_err());
            storage
                .upsert_organization_member(&organization.id, "bob@example.com", OrganizationRole::Admin)
                .await
                .unwrap();
            assert!(storage.workspace_role_for_user(&bob.id, &shared).await.unwrap().is_none());
            storage
                .upsert_workspace_member(&shared, "bob@example.com", WorkspaceRole::Viewer)
                .await
                .unwrap();

            // Ownership moves; an owner cannot be removed or leave a workspace without one.
            assert!(storage.remove_workspace_member(&shared, &owner.id).await.is_err());
            storage.transfer_workspace_ownership(&shared, &bob.id).await.unwrap();
            assert!(matches!(
                storage.workspace_role_for_user(&owner.id, &shared).await.unwrap(),
                Some(WorkspaceRole::Admin)
            ));
            assert!(storage.remove_organization_member(&organization.id, &bob.id).await.is_err());
            storage.transfer_organization_ownership(&organization.id, &ana.id).await.unwrap();
            assert!(storage.remove_organization_member(&organization.id, &ana.id).await.is_err());
            storage.remove_organization_member(&organization.id, &owner.id).await.unwrap();
            assert!(!storage.user_belongs_to_organization(&owner.id, &organization.id).await.unwrap());
            assert!(!storage.user_in_workspace_organization(&owner.id, &shared).await.unwrap());
            assert!(storage.workspace_role_for_user(&owner.id, &shared).await.unwrap().is_none());

            assert_eq!(storage.update_workspace_name(&shared, " Open ").await.unwrap().name, "Open");
            storage.delete_workspace(&shared).await.unwrap();
            assert!(storage.delete_workspace(&shared).await.is_err());
            assert!(!storage.workspace_exists(&shared).await.unwrap());
            assert_eq!(storage.list_workspaces().await.unwrap().len(), 1);
        }
    }
}
