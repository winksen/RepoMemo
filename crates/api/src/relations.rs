//! How things relate, for whoever asks (V0.11.292): the relations of a file, card, task, project or folder, with the
//! ones a reader may not see taken out.

use std::collections::HashSet;

use anyhow::Result;
use repomemo_domain::KnowledgeRelation;

use crate::RepoMemoCore;

/// Who is looking. A person reads what the workspace lets them read; CAIRN and the MCP endpoint never see what a closed
/// folder holds, nor that a file in it is related to anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeReader {
    Person,
    Agent,
}

/// The relations a reader may see.
pub(crate) fn visible_relations(
    relations: Vec<KnowledgeRelation>,
    closed_files: &HashSet<String>,
    closed_folders: &HashSet<String>,
) -> Vec<KnowledgeRelation> {
    let closed = |kind: &str, id: &String| match kind {
        "file" => closed_files.contains(id),
        "folder" => closed_folders.contains(id),
        _ => false,
    };
    relations
        .into_iter()
        .filter(|relation| {
            !closed(&relation.source_kind, &relation.source_id) && !closed(&relation.target_kind, &relation.target_id)
        })
        .collect()
}

impl RepoMemoCore {
    /// Every relation of a thing the reader may see. The caller has checked that the reader may read the workspace.
    pub async fn edges_for(
        &self,
        workspace_id: &str,
        kind: &str,
        id: &str,
        reader: EdgeReader,
    ) -> Result<Vec<KnowledgeRelation>> {
        let relations = self.storage.edges_for(workspace_id, kind, id).await?;
        if reader == EdgeReader::Person {
            return Ok(relations);
        }
        let closed_files = self.storage.closed_artifact_ids(workspace_id).await?;
        let closed_folders = self.storage.closed_folder_ids(workspace_id).await?;
        Ok(visible_relations(relations, &closed_files, &closed_folders))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relation(source: (&str, &str), target: (&str, &str)) -> KnowledgeRelation {
        KnowledgeRelation {
            source_kind: source.0.to_owned(),
            source_id: source.1.to_owned(),
            target_kind: target.0.to_owned(),
            target_id: target.1.to_owned(),
            relation: "cites".to_owned(),
            origin: "stated".to_owned(),
        }
    }

    #[test]
    fn an_agent_does_not_see_a_relation_that_touches_a_closed_folder() {
        let closed_files = HashSet::from(["secret".to_owned()]);
        let closed_folders = HashSet::from(["vault".to_owned()]);
        let found = visible_relations(
            vec![
                relation(("card", "c1"), ("file", "open")),
                relation(("card", "c1"), ("file", "secret")),
                relation(("file", "open"), ("folder", "vault")),
                relation(("task", "t1"), ("card", "c1")),
            ],
            &closed_files,
            &closed_folders,
        );
        assert_eq!(found.len(), 2);
        assert!(found
            .iter()
            .all(|relation| relation.target_id != "secret" && relation.target_id != "vault"));
    }
}
