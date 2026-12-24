//! Bringing an archive into a workspace that already holds things (V0.12.138): which items are new, which are there already and
//! which differ. What is there stays as it is, so the same archive a second time adds nothing.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{ArchiveArtifact, ArchiveIntegrations, WorkspaceArchiveData};

/// The most names a preview lists for one kind.
const NAMES_SHOWN: usize = 20;

/// The archive's id of each item that is there already, to the id it has in the workspace.
#[derive(Debug, Clone, Default)]
pub struct ArchiveMatches {
    pub sources: HashMap<String, String>,
    pub folders: HashMap<String, String>,
    pub artifacts: HashMap<String, String>,
    pub cards: HashMap<String, String>,
    pub tasks: HashMap<String, String>,
    pub projects: HashMap<String, String>,
    pub milestones: HashMap<String, String>,
    pub labels: HashMap<String, String>,
    pub states: HashMap<String, String>,
}

/// What an archive would change of one kind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveMergeKind {
    /// `files`, `memory_cards`, `tasks` or `projects`.
    pub kind: String,
    pub new: u64,
    pub same: u64,
    pub changed: u64,
    /// The first names of what is there and differs; those are left as they are.
    pub changed_names: Vec<String>,
}

/// Takes what the workspace already has out of `incoming`. Returns where each such item is, by the archive's ids.
fn take_known<T>(
    summary: Option<(&str, &mut Vec<ArchiveMergeKind>)>,
    incoming: &mut Vec<T>,
    current: &[T],
    // The item's id and its name.
    called: impl Fn(&T) -> (&str, &str),
    incoming_key: impl Fn(&T) -> String,
    current_key: impl Fn(&T) -> String,
    // The workspace's own item first.
    same: impl Fn(&T, &T) -> bool,
) -> HashMap<String, String> {
    let mut there: HashMap<String, Vec<&T>> = HashMap::new();
    for item in current.iter().rev() {
        there.entry(current_key(item)).or_default().push(item);
    }
    let mut known = HashMap::new();
    let (mut equal, mut changed_names) = (0, Vec::new());
    incoming.retain(|item| {
        // Two items with one key are matched one by one, so none stands for both.
        let Some(own) = there.get_mut(&incoming_key(item)).and_then(Vec::pop) else {
            return true;
        };
        if same(own, item) {
            equal += 1;
        } else {
            changed_names.push(called(item).1.to_owned());
        }
        known.insert(called(item).0.to_owned(), called(own).0.to_owned());
        false
    });
    if let Some((kind, kinds)) = summary {
        let changed = changed_names.len() as u64;
        changed_names.truncate(NAMES_SHOWN);
        kinds.push(ArchiveMergeKind {
            kind: kind.to_owned(),
            new: incoming.len() as u64,
            same: equal,
            changed,
            changed_names,
        });
    }
    known
}

/// Each folder's path from the top, by its id.
fn folder_paths(data: &WorkspaceArchiveData) -> HashMap<String, String> {
    let by_id: HashMap<&str, _> = data.folders.iter().map(|folder| (folder.id.as_str(), folder)).collect();
    data.folders
        .iter()
        .map(|folder| {
            let mut names = vec![folder.name.as_str()];
            let mut above = folder.parent_id.as_deref();
            // An archive's folders were checked to be a tree; the bound is for a workspace that is not.
            while let Some(parent) = above
                .and_then(|id| by_id.get(id))
                .filter(|_| names.len() <= by_id.len())
            {
                names.push(parent.name.as_str());
                above = parent.parent_id.as_deref();
            }
            names.reverse();
            (folder.id.clone(), names.join("\u{0}"))
        })
        .collect()
}

impl WorkspaceArchiveData {
    /// Leaves only what `current`, the workspace's own records, does not have, and says what was found.
    ///
    /// A file is known by its source, folder and path; a card, a task, a project or a schedule by its name and the moment it was
    /// made, which an import keeps; a label, a state, a term, a search or a view by its name.
    pub fn keep_new(&mut self, current: &WorkspaceArchiveData) -> (ArchiveMatches, Vec<ArchiveMergeKind>) {
        let mut kinds = Vec::new();
        let mut found = ArchiveMatches::default();

        let file_keys = |data: &WorkspaceArchiveData| {
            let folders = folder_paths(data);
            let sources: HashMap<String, String> = data
                .sources
                .iter()
                .map(|source| (source.id.clone(), source.name.clone()))
                .collect();
            move |file: &ArchiveArtifact| {
                let folder = file.folder_id.as_ref().and_then(|id| folders.get(id));
                let source = sources.get(&file.source_id);
                format!("{source:?}\n{folder:?}\n{}", file.path)
            }
        };
        let (incoming_file, current_file) = (file_keys(self), file_keys(current));
        found.artifacts = take_known(
            Some(("files", &mut kinds)),
            &mut self.artifacts,
            &current.artifacts,
            |file| (&file.id, &file.path),
            incoming_file,
            current_file,
            |own, file| own.content_hash == file.content_hash,
        );
        // A synced source keeps only what its remote has, so nothing is added to one.
        let own_sources: Vec<_> = current
            .sources
            .iter()
            .filter(|source| matches!(source.source_type.as_str(), "upload" | "manual"))
            .cloned()
            .collect();
        found.sources = take_known(
            None,
            &mut self.sources,
            &own_sources,
            |source| (&source.id, &source.name),
            |source| source.name.clone(),
            |source| source.name.clone(),
            |_, _| true,
        );
        // A source none of the new files came from has nothing to bring.
        let used: HashSet<&str> = self.artifacts.iter().map(|file| file.source_id.as_str()).collect();
        self.sources.retain(|source| used.contains(source.id.as_str()));
        let (incoming_folders, current_folders) = (folder_paths(self), folder_paths(current));
        found.folders = take_known(
            None,
            &mut self.folders,
            &current.folders,
            |folder| (&folder.id, &folder.name),
            |folder| incoming_folders[&folder.id].clone(),
            |folder| current_folders[&folder.id].clone(),
            |_, _| true,
        );
        found.cards = take_known(
            Some(("memory_cards", &mut kinds)),
            &mut self.memory_cards,
            &current.memory_cards,
            |card| (&card.id, &card.title),
            |card| format!("{}\n{}", card.created_at, card.title),
            |card| format!("{}\n{}", card.created_at, card.title),
            |own, card| own.body_markdown == card.body_markdown,
        );
        found.tasks = take_known(
            Some(("tasks", &mut kinds)),
            &mut self.tasks,
            &current.tasks,
            |task| (&task.id, &task.title),
            |task| format!("{}\n{}", task.created_at, task.title),
            |task| format!("{}\n{}", task.created_at, task.title),
            // An import adds who made the task to the end of its description.
            |own, task| {
                (&own.status, &own.priority, &own.due_at) == (&task.status, &task.priority, &task.due_at)
                    && own.description.starts_with(task.description.trim_end())
            },
        );
        let work = &mut self.work;
        found.projects = take_known(
            Some(("projects", &mut kinds)),
            &mut work.projects,
            &current.work.projects,
            |project| (&project.id, &project.name),
            |project| format!("{}\n{}", project.created_at, project.name),
            |project| format!("{}\n{}", project.created_at, project.name),
            |own, project| {
                (&own.status, &own.target_date) == (&project.status, &project.target_date)
                    && own.goal.starts_with(project.goal.trim_end())
            },
        );
        let here = |project: &str| found.projects.get(project).map_or(project, String::as_str).to_owned();
        found.milestones = take_known(
            None,
            &mut work.milestones,
            &current.work.milestones,
            |milestone| (&milestone.id, &milestone.name),
            |milestone| format!("{}\n{}", here(&milestone.project_id), milestone.name),
            |milestone| format!("{}\n{}", milestone.project_id, milestone.name),
            |_, _| true,
        );
        found.labels = take_known(
            None,
            &mut work.labels,
            &current.work.labels,
            |label| (&label.id, &label.name),
            |label| label.name.to_lowercase(),
            |label| label.name.to_lowercase(),
            |_, _| true,
        );
        found.states = take_known(
            None,
            &mut work.workflow_states,
            &current.work.workflow_states,
            |state| (&state.id, &state.name),
            |state| state.name.to_lowercase(),
            |state| state.name.to_lowercase(),
            |_, _| true,
        );
        take_known(
            None,
            &mut work.recurring,
            &current.work.recurring,
            |recurring| (&recurring.id, &recurring.title),
            |recurring| format!("{}\n{}", recurring.created_at, recurring.title),
            |recurring| format!("{}\n{}", recurring.created_at, recurring.title),
            |_, _| true,
        );
        take_known(
            None,
            &mut work.updates,
            &current.work.updates,
            |update| (&update.id, &update.summary),
            |update| format!("{}\n{}", here(&update.project_id), update.created_at),
            |update| format!("{}\n{}", update.project_id, update.created_at),
            |_, _| true,
        );
        let views: HashSet<&str> = current.work.task_views.iter().map(|view| view.name.as_str()).collect();
        work.task_views.retain(|view| !views.contains(view.name.as_str()));
        let searches: HashSet<_> = current
            .saved_searches
            .iter()
            .map(|search| (search.name.as_str(), search.query.as_str()))
            .collect();
        self.saved_searches
            .retain(|search| !searches.contains(&(search.name.as_str(), search.query.as_str())));

        // What belongs to an item that is there already stays with the archive.
        let known_file = |id: &str| found.artifacts.contains_key(id);
        self.lifecycle.retain(|entry| !known_file(&entry.artifact_id));
        self.comments.retain(|comment| !known_file(&comment.artifact_id));
        self.versions.retain(|version| !known_file(&version.artifact_id));
        work.file_labels.retain(|file| !known_file(&file.artifact_id));
        work.file_reviews.retain(|file| !known_file(&file.artifact_id));
        work.task_extras
            .retain(|extra| !found.tasks.contains_key(&extra.task_id));
        let end = |id: &str| {
            let own = found.artifacts.get(id).or_else(|| found.cards.get(id));
            own.map_or(id, String::as_str).to_owned()
        };
        let links: HashSet<_> = current
            .work
            .typed_links
            .iter()
            .map(|link| (link.from_id.clone(), link.to_id.clone(), link.relation.as_str()))
            .collect();
        work.typed_links
            .retain(|link| !links.contains(&(end(&link.from_id), end(&link.to_id), link.relation.as_str())));
        // The numbers here go on from the workspace's own.
        work.task_counter = 0;
        for extra in &mut work.task_extras {
            extra.number = 0;
        }
        // The workspace keeps its settings and its models, and another workspace's publishing is not its history.
        self.workspace.settings = serde_json::json!({});
        self.cairn = None;
        self.integrations = ArchiveIntegrations {
            connectors: std::mem::take(&mut self.integrations.connectors),
            publications: Vec::new(),
        };
        let new_sources: HashSet<&str> = self.sources.iter().map(|source| source.id.as_str()).collect();
        self.integrations
            .connectors
            .retain(|connector| new_sources.contains(connector.source_id.as_str()));
        (found, kinds)
    }
}
