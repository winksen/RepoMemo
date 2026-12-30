//! Templates saved by the administrators of an organization (V0.6.23). The text is validated by the caller against the
//! same rules as every template file; storage keeps it, versioned and append-only, and says who owns an id.

use super::*;

/// One saved version of an organization's template.
#[derive(Debug, Clone)]
pub struct StoredOrganizationTemplate {
    pub organization_id: String,
    pub template_id: String,
    pub version: i64,
    pub name: String,
    pub summary: String,
    /// The template file as saved.
    pub definition: String,
    pub note: String,
    pub created_by: Option<SharedUser>,
    pub created_at: String,
}

const SELECT_TEMPLATE: &str = r#"
    SELECT saved.organization_id, saved.template_id, saved.version, saved.name, saved.summary, saved.definition_json,
           saved.note, saved.created_at, users.id, users.display_name, users.email
    FROM organization_templates AS saved
    LEFT JOIN users ON users.id = saved.created_by_user_id"#;

impl db::FromDbRow for StoredOrganizationTemplate {
    fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            organization_id: row.get(0)?,
            template_id: row.get(1)?,
            version: row.get(2)?,
            name: row.get(3)?,
            summary: row.get(4)?,
            definition: row.get(5)?,
            note: row.get(6)?,
            created_at: row.get(7)?,
            created_by: match row.get(8)? {
                Some(id) => Some(SharedUser {
                    id,
                    display_name: row.get(9)?,
                    email: row.get(10)?,
                }),
                None => None,
            },
        })
    }
}

impl StorageEngine {
    /// The organization that owns a template id, when one saved it.
    pub async fn organization_template_owner(&self, template_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT organization_id FROM organization_templates WHERE template_id = ?1 LIMIT 1")
            .bind(template_id)
            .scalar_optional::<String>()
            .await?)
    }

    /// The newest version of each template, of one organization or (with none) of all of them, by id.
    pub async fn latest_organization_templates(
        &self,
        organization_id: Option<&str>,
    ) -> Result<Vec<StoredOrganizationTemplate>> {
        Ok(self.db.read(format!(
            r#"{SELECT_TEMPLATE}
               WHERE (CAST(?1 AS TEXT) IS NULL OR saved.organization_id = ?1)
                 AND saved.version = (SELECT MAX(version) FROM organization_templates AS later
                                      WHERE later.organization_id = saved.organization_id AND later.template_id = saved.template_id)
               ORDER BY saved.template_id, saved.organization_id"#
        ))
        .bind(organization_id)
        .fetch_all_as()
        .await?)
    }

    /// Every version of one template of an organization, newest first.
    pub async fn organization_template_versions(
        &self,
        organization_id: &str,
        template_id: &str,
    ) -> Result<Vec<StoredOrganizationTemplate>> {
        Ok(self
            .db
            .read(format!(
            "{SELECT_TEMPLATE} WHERE saved.organization_id = ?1 AND saved.template_id = ?2 ORDER BY saved.version DESC"
        ))
            .bind(organization_id)
            .bind(template_id)
            .fetch_all_as()
            .await?)
    }

    /// Saves the next version of a template. `version` must be exactly one more than the newest saved (1 for a new
    /// template), and the id must be new or already this organization's, both checked in the transaction that writes.
    #[expect(clippy::too_many_arguments, reason = "CPLX-4: the columns of the row")]
    pub async fn save_organization_template(
        &self,
        organization_id: &str,
        template_id: &str,
        version: i64,
        name: &str,
        summary: &str,
        definition: &str,
        note: &str,
        saved_by: &str,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        tx.lock("organizations", organization_id).await?;
        let owner = tx
            .query("SELECT organization_id FROM organization_templates WHERE template_id = ?1 LIMIT 1")
            .bind(template_id)
            .scalar_optional::<String>()
            .await?;
        if owner.as_deref().is_some_and(|owner| owner != organization_id) {
            repomemo_domain::bail_conflict!("That template id belongs to another organization. Choose another id.");
        }
        let newest = tx.query(
            "SELECT COALESCE(MAX(version), 0) FROM organization_templates WHERE organization_id = ?1 AND template_id = ?2",
        )
        .bind(organization_id)
        .bind(template_id)
        .scalar::<i64>()
        .await?;
        if version != newest + 1 {
            repomemo_domain::bail_conflict!(
                "The newest saved version of this template is {newest}, so the next one must be version {}; the file says {version}.",
                newest + 1
            );
        }
        tx.query(
            r#"INSERT INTO organization_templates
               (id, organization_id, template_id, version, name, summary, definition_json, note, created_by_user_id, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(organization_id)
        .bind(template_id)
        .bind(version)
        .bind(name)
        .bind(summary)
        .bind(definition)
        .bind(note)
        .bind(saved_by)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The organization a workspace belongs to.
    pub async fn workspace_organization(&self, workspace_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT organization_id FROM workspace_organizations WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar_optional::<String>()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn an_organization_template_keeps_every_version_and_its_owner(storage) {
            let user = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
            let ours = storage.create_organization(&user.id, "Ours").await.unwrap().id;
            let theirs = storage.create_organization(&user.id, "Theirs").await.unwrap().id;
            let save = |organization: String, version: i64| {
                let (storage, user) = (storage.clone(), user.id.clone());
                async move {
                    storage
                        .save_organization_template(&organization, "ops", version, "Ops", "Sum", "{}", "", &user)
                        .await
                }
            };
            save(ours.clone(), 1).await.unwrap();
            save(ours.clone(), 2).await.unwrap();
            // A version out of turn, and an id another organization owns.
            assert!(save(ours.clone(), 2).await.is_err());
            assert!(save(theirs.clone(), 1).await.is_err());
            assert_eq!(storage.organization_template_owner("ops").await.unwrap(), Some(ours.clone()));
            assert_eq!(storage.organization_template_owner("none").await.unwrap(), None);
            let versions = storage.organization_template_versions(&ours, "ops").await.unwrap();
            assert_eq!(versions.iter().map(|saved| saved.version).collect::<Vec<_>>(), [2, 1]);
            assert_eq!(versions[0].created_by.as_ref().unwrap().display_name, "Owner");
            assert_eq!(storage.latest_organization_templates(None).await.unwrap().len(), 1);
            assert_eq!(storage.latest_organization_templates(Some(&ours)).await.unwrap()[0].version, 2);
            assert!(storage.latest_organization_templates(Some(&theirs)).await.unwrap().is_empty());
            let workspace = storage.create_shared_workspace(&user.id, &ours, "W").await.unwrap().workspace.id;
            assert_eq!(storage.workspace_organization(&workspace).await.unwrap(), Some(ours));
        }
    }
}
