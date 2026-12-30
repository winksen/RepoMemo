//! The workspace's glossary (V0.11.301): terms with synonyms and a definition. A proposed term waits for a person; an approved one
//! is what CAIRN, search and the pages read.

use super::*;
use repomemo_domain::{GlossaryEvidence, GlossaryTerm};

/// The most terms a glossary holds, so one workspace cannot grow it without end.
pub const GLOSSARY_MAX_TERMS: i64 = 2000;

/// A term as written, checked: trimmed, within bounds, with its synonyms free of repeats.
pub fn clean_term(term: &str, synonyms: &[String], definition: &str) -> Result<(String, Vec<String>, String)> {
    let term = term.split_whitespace().collect::<Vec<_>>().join(" ");
    if term.is_empty() || term.chars().count() > repomemo_domain::limits::SHORT_NAME_CHARS {
        repomemo_domain::bail_invalid!("A term is one to 80 characters.");
    }
    let definition = definition.trim().to_owned();
    if definition.chars().count() > repomemo_domain::limits::GLOSSARY_DEFINITION_CHARS {
        repomemo_domain::bail_invalid!("A definition is at most 1000 characters.");
    }
    let mut kept: Vec<String> = Vec::new();
    for synonym in synonyms {
        let synonym = synonym.split_whitespace().collect::<Vec<_>>().join(" ");
        if synonym.is_empty()
            || synonym.eq_ignore_ascii_case(&term)
            || kept.iter().any(|known| known.eq_ignore_ascii_case(&synonym))
        {
            continue;
        }
        if synonym.chars().count() > repomemo_domain::limits::SHORT_NAME_CHARS {
            repomemo_domain::bail_invalid!("A synonym is at most 80 characters.");
        }
        kept.push(synonym);
    }
    if kept.len() > 10 {
        repomemo_domain::bail_invalid!("A term has at most 10 synonyms.");
    }
    Ok((term, kept, definition))
}

type TermRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
);

fn from_row(row: TermRow) -> GlossaryTerm {
    let (id, term, synonyms, definition, evidence, state, approved_at, created_at, updated_at) = row;
    GlossaryTerm {
        id,
        term,
        synonyms: serde_json::from_str(&synonyms).unwrap_or_default(),
        definition,
        evidence: serde_json::from_str(&evidence).unwrap_or_default(),
        state,
        approved_at,
        created_at,
        updated_at,
    }
}

const COLUMNS: &str = "id, term, synonyms_json, definition, evidence_json, state, approved_at, created_at, updated_at";

impl StorageEngine {
    /// The terms of a workspace by name, only the approved ones when asked.
    pub async fn list_glossary(&self, workspace_id: &str, approved_only: bool) -> Result<Vec<GlossaryTerm>> {
        let rows = self
            .db
            .read(format!(
                "SELECT {COLUMNS} FROM glossary_terms WHERE workspace_id = ?1 AND (?2 = 0 OR state = 'approved') \
                 ORDER BY lower(term), id LIMIT {GLOSSARY_MAX_TERMS}"
            ))
            .bind(workspace_id)
            .bind(approved_only)
            .fetch_all_as::<TermRow>()
            .await?;
        Ok(rows.into_iter().map(from_row).collect())
    }

    async fn glossary_term(&self, workspace_id: &str, id: &str) -> Result<GlossaryTerm> {
        self.db
            .write(format!(
                "SELECT {COLUMNS} FROM glossary_terms WHERE workspace_id = ?1 AND id = ?2"
            ))
            .bind(workspace_id)
            .bind(id)
            .fetch_optional_as::<TermRow>()
            .await?
            .map(from_row)
            .ok_or_else(|| repomemo_domain::not_found!("That term was not found."))
    }

    /// Adds a term. A person's own term is approved at once; proposals are not. A name already in the glossary is refused.
    #[expect(clippy::too_many_arguments, reason = "CPLX-4: the columns of the row")]
    pub async fn create_glossary_term(
        &self,
        workspace_id: &str,
        term: &str,
        synonyms: &[String],
        definition: &str,
        evidence: &[GlossaryEvidence],
        approved: bool,
        person: Option<&str>,
    ) -> Result<GlossaryTerm> {
        let (term, synonyms, definition) = clean_term(term, synonyms, definition)?;
        let count = self
            .db
            .write("SELECT COUNT(*) FROM glossary_terms WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        if count >= GLOSSARY_MAX_TERMS {
            repomemo_domain::bail_conflict!("The glossary is full.");
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let inserted = self
            .db
            .write(
                "INSERT INTO glossary_terms (id, workspace_id, term, synonyms_json, definition, evidence_json, state, \
             proposed_by, approved_by, approved_at, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11) ON CONFLICT DO NOTHING",
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(&term)
            .bind(serde_json::to_string(&synonyms)?)
            .bind(&definition)
            .bind(serde_json::to_string(evidence)?)
            .bind(if approved { "approved" } else { "proposed" })
            .bind(person)
            .bind(person.filter(|_| approved))
            .bind(approved.then(|| now.clone()))
            .bind(&now)
            .execute()
            .await?;
        if inserted == 0 {
            repomemo_domain::bail_conflict!("The glossary already has a term named \"{term}\".");
        }
        self.glossary_term(workspace_id, &id).await
    }

    /// Changes a term's name, synonyms and definition. Its state stays.
    pub async fn update_glossary_term(
        &self,
        workspace_id: &str,
        id: &str,
        term: &str,
        synonyms: &[String],
        definition: &str,
    ) -> Result<GlossaryTerm> {
        let (term, synonyms, definition) = clean_term(term, synonyms, definition)?;
        let taken = self
            .db
            .write(
                "SELECT COUNT(*) FROM glossary_terms WHERE workspace_id = ?1 AND lower(term) = lower(?2) AND id <> ?3",
            )
            .bind(workspace_id)
            .bind(&term)
            .bind(id)
            .scalar::<i64>()
            .await?;
        if taken > 0 {
            repomemo_domain::bail_conflict!("The glossary already has a term named \"{term}\".");
        }
        let changed = self
            .db
            .write(
                "UPDATE glossary_terms SET term = ?3, synonyms_json = ?4, definition = ?5, updated_at = ?6 \
             WHERE workspace_id = ?1 AND id = ?2",
            )
            .bind(workspace_id)
            .bind(id)
            .bind(&term)
            .bind(serde_json::to_string(&synonyms)?)
            .bind(&definition)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("That term was not found.");
        }
        self.glossary_term(workspace_id, id).await
    }

    /// Approves a proposed term in a person's name.
    pub async fn approve_glossary_term(&self, workspace_id: &str, id: &str, person: &str) -> Result<GlossaryTerm> {
        let now = Utc::now().to_rfc3339();
        let changed = self
            .db
            .write(
                "UPDATE glossary_terms SET state = 'approved', approved_by = ?3, approved_at = ?4, updated_at = ?4 \
             WHERE workspace_id = ?1 AND id = ?2",
            )
            .bind(workspace_id)
            .bind(id)
            .bind(person)
            .bind(&now)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("That term was not found.");
        }
        self.glossary_term(workspace_id, id).await
    }

    /// Removes a term, proposed or approved. Returns whether there was one.
    pub async fn delete_glossary_term(&self, workspace_id: &str, id: &str) -> Result<bool> {
        Ok(self
            .db
            .write("DELETE FROM glossary_terms WHERE workspace_id = ?1 AND id = ?2")
            .bind(workspace_id)
            .bind(id)
            .execute()
            .await?
            > 0)
    }

    /// A term of an archive, approved, inside the import's transaction.
    pub(crate) async fn insert_imported_term(
        &self,
        tx: &mut db::Tx,
        workspace_id: &str,
        term: &repomemo_domain::ArchiveGlossaryTerm,
        now: &str,
    ) -> Result<()> {
        let Ok((name, synonyms, definition)) = clean_term(&term.term, &term.synonyms, &term.definition) else {
            return Ok(());
        };
        tx.query(
            "INSERT INTO glossary_terms (id, workspace_id, term, synonyms_json, definition, evidence_json, state, approved_at, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, '[]', 'approved', ?6, ?6, ?6) ON CONFLICT DO NOTHING",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace_id)
        .bind(name)
        .bind(serde_json::to_string(&synonyms)?)
        .bind(definition)
        .bind(now)
        .execute()
        .await?;
        Ok(())
    }

    /// Proposes terms found in the workspace; a name the glossary already has is left as it is. Returns how many were new.
    pub async fn propose_glossary_terms(
        &self,
        workspace_id: &str,
        proposals: &[(String, String, GlossaryEvidence)],
    ) -> Result<usize> {
        let mut added = 0;
        for (term, definition, evidence) in proposals {
            match self
                .create_glossary_term(
                    workspace_id,
                    term,
                    &[],
                    definition,
                    std::slice::from_ref(evidence),
                    false,
                    None,
                )
                .await
            {
                Ok(_) => added += 1,
                Err(error) if repomemo_domain::classify(&error).is_some() => {}
                Err(error) => return Err(error),
            }
        }
        Ok(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_term_is_trimmed_and_its_synonyms_lose_repeats_and_the_term_itself() {
        let (term, synonyms, definition) = clean_term(
            "  Cold   storage ",
            &[
                "archive tier".to_owned(),
                "Archive Tier".to_owned(),
                "cold storage".to_owned(),
                " ".to_owned(),
            ],
            "  Slow, cheap disks.  ",
        )
        .unwrap();
        assert_eq!(term, "Cold storage");
        assert_eq!(synonyms, vec!["archive tier"]);
        assert_eq!(definition, "Slow, cheap disks.");
        assert!(clean_term("", &[], "").is_err());
        assert!(clean_term(&"x".repeat(81), &[], "").is_err());
        assert!(clean_term("a", &(0..11).map(|n| format!("s{n}")).collect::<Vec<_>>(), "").is_err());
    }

    crate::tests_postgres::on_both! {
        async fn a_term_is_proposed_approved_and_removed(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let term = storage.create_glossary_term(&workspace, "Cold storage", &[], "Slow.", &[], false, None).await.unwrap();
            assert!(storage.create_glossary_term(&workspace, "Cold storage", &[], "", &[], true, None).await.is_err());
            assert!(storage.list_glossary(&workspace, true).await.unwrap().is_empty());
            storage.approve_glossary_term(&workspace, &term.id, &user).await.unwrap();
            let changed = storage.update_glossary_term(&workspace, &term.id, "Archive", &["cold".to_owned()], "Cheap.").await.unwrap();
            assert_eq!((changed.term.as_str(), changed.state.as_str()), ("Archive", "approved"));
            assert_eq!(storage.list_glossary(&workspace, true).await.unwrap().len(), 1);
            assert!(storage.delete_glossary_term(&workspace, &term.id).await.unwrap());
            assert!(!storage.delete_glossary_term(&workspace, &term.id).await.unwrap());
        }
    }
}
