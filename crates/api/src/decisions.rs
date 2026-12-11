//! The decisions of a workspace (V0.11.297): the files that hold a decision record, each with its status, who decided and
//! when, the decision it replaces and the one that replaced it, and how many tasks, projects and memory cards name it.

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use repomemo_domain::{DecisionEntry, DecisionRef};
use repomemo_storage::DecisionRow;

use crate::{EdgeReader, RepoMemoCore};

/// The decisions in the order a page lists them: each current decision, the newest first, followed by the ones it replaced,
/// the nearest first. A decision whose replacement is not a decision record is listed as current, with the status superseded.
pub(crate) fn arrange(rows: Vec<DecisionRow>, citations: &HashMap<String, (i64, i64, i64)>) -> Vec<DecisionEntry> {
    let titles: HashMap<&str, &str> = rows
        .iter()
        .map(|row| (row.artifact_id.as_str(), row.title.as_str()))
        .collect();
    let mut entries: HashMap<String, DecisionEntry> = rows
        .iter()
        .map(|row| {
            let (tasks, projects, cards) = citations.get(&row.artifact_id).copied().unwrap_or_default();
            let superseded_by = row.superseded_by.as_deref().and_then(|id| {
                titles.get(id).map(|title| DecisionRef {
                    id: id.to_owned(),
                    title: (*title).to_owned(),
                })
            });
            (
                row.artifact_id.clone(),
                DecisionEntry {
                    artifact_id: row.artifact_id.clone(),
                    title: row.title.clone(),
                    path: row.path.clone(),
                    status: if row.superseded_by.is_some() {
                        "superseded".to_owned()
                    } else {
                        row.record.status.clone()
                    },
                    decided_on: row.record.decided_on.clone(),
                    deciders: row.record.deciders.clone(),
                    superseded_by,
                    replaces: Vec::new(),
                    tasks,
                    projects,
                    cards,
                },
            )
        })
        .collect();
    let mut replaced_by: HashMap<String, Vec<String>> = HashMap::new();
    for row in &rows {
        if let Some(successor) = row.superseded_by.as_deref().filter(|id| titles.contains_key(id)) {
            replaced_by
                .entry(successor.to_owned())
                .or_default()
                .push(row.artifact_id.clone());
        }
    }
    for (successor, replaced) in &mut replaced_by {
        replaced.sort_by(|left, right| {
            entries[right]
                .decided_on
                .cmp(&entries[left].decided_on)
                .then(left.cmp(right))
        });
        let refs = replaced
            .iter()
            .map(|id| DecisionRef {
                id: id.clone(),
                title: entries[id].title.clone(),
            })
            .collect();
        if let Some(entry) = entries.get_mut(successor) {
            entry.replaces = refs;
        }
    }
    let mut heads: Vec<&DecisionRow> = rows
        .iter()
        .filter(|row| entries[&row.artifact_id].superseded_by.is_none())
        .collect();
    heads.sort_by(|left, right| {
        right
            .record
            .decided_on
            .cmp(&left.record.decided_on)
            .then(left.title.cmp(&right.title))
    });
    let mut ordered = Vec::new();
    let mut seen = HashSet::new();
    fn walk(
        id: &str,
        entries: &HashMap<String, DecisionEntry>,
        ordered: &mut Vec<DecisionEntry>,
        seen: &mut HashSet<String>,
    ) {
        if !seen.insert(id.to_owned()) {
            return;
        }
        let entry = &entries[id];
        ordered.push(entry.clone());
        for earlier in entry.replaces.clone() {
            walk(&earlier.id, entries, ordered, seen);
        }
    }
    for head in heads {
        walk(&head.artifact_id, &entries, &mut ordered, &mut seen);
    }
    // A chain that loops back on itself has no head; it is still listed.
    for row in &rows {
        walk(&row.artifact_id, &entries, &mut ordered, &mut seen);
    }
    ordered
}

impl RepoMemoCore {
    /// The decisions of a workspace the reader may see. The caller has checked that the reader may read the workspace.
    pub async fn decisions(&self, workspace_id: &str, reader: EdgeReader) -> Result<Vec<DecisionEntry>> {
        let mut rows = self.storage.decision_rows(workspace_id).await?;
        if reader == EdgeReader::Agent {
            let closed = self.storage.closed_artifact_ids(workspace_id).await?;
            rows.retain(|row| !closed.contains(&row.artifact_id));
            for row in &mut rows {
                if row.superseded_by.as_ref().is_some_and(|id| closed.contains(id)) {
                    row.superseded_by = None;
                }
            }
        }
        let citations = self.storage.decision_citations(workspace_id).await?;
        Ok(arrange(rows, &citations))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repomemo_domain::DecisionRecord;

    fn row(id: &str, date: &str, status: &str, superseded_by: Option<&str>) -> DecisionRow {
        DecisionRow {
            artifact_id: id.to_owned(),
            title: format!("Decision {id}"),
            path: format!("decisions/{id}.md"),
            record: DecisionRecord {
                status: status.to_owned(),
                decided_on: Some(date.to_owned()),
                deciders: vec!["Ana".to_owned()],
                origin: "adr".to_owned(),
            },
            superseded_by: superseded_by.map(str::to_owned),
        }
    }

    #[test]
    fn a_chain_of_three_lists_the_newest_first_and_the_others_after_it_in_order() {
        let rows = vec![
            row("a", "2025-01-01", "accepted", Some("b")),
            row("b", "2025-06-01", "accepted", Some("c")),
            row("c", "2026-01-01", "accepted", None),
            row("d", "2025-09-01", "proposed", None),
        ];
        let mut citations = HashMap::new();
        citations.insert("c".to_owned(), (2, 1, 3));
        let listed = arrange(rows, &citations);
        let ids: Vec<&str> = listed.iter().map(|entry| entry.artifact_id.as_str()).collect();
        assert_eq!(ids, ["c", "b", "a", "d"]);
        assert_eq!(listed[0].status, "accepted");
        assert_eq!(
            listed[1].status, "superseded",
            "a replaced decision is superseded whatever it says"
        );
        assert_eq!(listed[0].replaces[0].id, "b");
        assert_eq!(listed[1].superseded_by.as_ref().unwrap().id, "c");
        assert_eq!((listed[0].tasks, listed[0].projects, listed[0].cards), (2, 1, 3));
    }

    #[test]
    fn a_loop_of_replacements_is_still_listed_once() {
        let listed = arrange(
            vec![
                row("a", "2025-01-01", "accepted", Some("b")),
                row("b", "2025-02-01", "accepted", Some("a")),
            ],
            &HashMap::new(),
        );
        assert_eq!(listed.len(), 2);
    }
}
