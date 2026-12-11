//! How things relate, for whoever asks (V0.11.292): the relations of a file, card, task, project or folder, with the
//! ones a reader may not see taken out.

use std::collections::HashSet;

use anyhow::Result;
use repomemo_domain::{Connection, KnowledgeRelation};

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

    /// What a thing is connected to, named, for its page.
    pub async fn connections(
        &self,
        workspace_id: &str,
        kind: &str,
        id: &str,
        reader: EdgeReader,
    ) -> Result<Vec<Connection>> {
        let relations = self.edges_for(workspace_id, kind, id, reader).await?;
        let mut titles = std::collections::HashMap::new();
        for other in ["file", "card", "task", "project", "folder"] {
            let mut ids: Vec<String> = relations
                .iter()
                .flat_map(|relation| {
                    [
                        (&relation.source_kind, &relation.source_id),
                        (&relation.target_kind, &relation.target_id),
                    ]
                })
                .filter(|(found, _)| found.as_str() == other)
                .map(|(_, found_id)| found_id.clone())
                .collect();
            ids.sort();
            ids.dedup();
            for (found_id, title) in self.storage.relation_titles(workspace_id, other, &ids).await? {
                titles.insert((other.to_owned(), found_id), title);
            }
        }
        Ok(connections_from(kind, id, relations, &titles))
    }
}

/// What a thing is connected to, from its relations: the other end of each, named. Where a file lives is not a
/// connection to list. A thing the workspace no longer holds is left out.
pub(crate) fn connections_from(
    kind: &str,
    id: &str,
    relations: Vec<KnowledgeRelation>,
    titles: &std::collections::HashMap<(String, String), String>,
) -> Vec<Connection> {
    let mut found: Vec<Connection> = relations
        .into_iter()
        .filter(|relation| relation.origin != "structure")
        .filter_map(|relation| {
            let outgoing = relation.source_kind == kind && relation.source_id == id;
            let (other_kind, other_id) = if outgoing {
                (relation.target_kind, relation.target_id)
            } else {
                (relation.source_kind, relation.source_id)
            };
            if other_kind == kind && other_id == id {
                return None;
            }
            let title = titles.get(&(other_kind.clone(), other_id.clone()))?.clone();
            Some(Connection {
                direction: if outgoing { "to" } else { "from" }.to_owned(),
                relation: relation.relation,
                origin: relation.origin,
                kind: other_kind,
                id: other_id,
                title,
            })
        })
        .collect();
    found.sort_by(|left, right| {
        (&left.relation, &left.direction, &left.title).cmp(&(&right.relation, &right.direction, &right.title))
    });
    found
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
    fn a_page_lists_the_other_end_of_each_relation_by_name_and_not_where_files_live() {
        let mut structure = relation(("file", "a"), ("folder", "f"));
        structure.origin = "structure".to_owned();
        let titles = std::collections::HashMap::from([
            (("card".to_owned(), "c1".to_owned()), "Retry policy".to_owned()),
            (("file".to_owned(), "b".to_owned()), "Guide".to_owned()),
        ]);
        let found = connections_from(
            "file",
            "a",
            vec![
                relation(("card", "c1"), ("file", "a")),
                relation(("file", "a"), ("file", "b")),
                relation(("file", "a"), ("file", "gone")),
                structure,
            ],
            &titles,
        );
        assert_eq!(found.len(), 2);
        assert_eq!(
            (found[0].direction.as_str(), found[0].title.as_str()),
            ("from", "Retry policy")
        );
        assert_eq!((found[1].direction.as_str(), found[1].title.as_str()), ("to", "Guide"));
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
