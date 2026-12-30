//! The work of the 0.7 line in a workspace archive (V0.7.19): projects, milestones, labels, named workflow states, task relations,
//! recurring schedules and project updates, out as plain records named by the archive's own ids and back in as new records.
//!
//! Every relation is carried through the archive's ids only, so a record can never end up pointing at something of another
//! workspace (the check refuses such an archive before this runs). Nobody is credited by account: the importer is the author of
//! what comes back, with the name the archive gives kept in the text, as for the rest of an archive. **A recurring task always
//! comes back paused** (or stopped, if it was), so nothing is made until someone resumes it.

use super::*;
use crate::archive::archive_review;
use crate::archive_import::by_archive_id;
use crate::typed_links::TYPED_RELATIONS;
use repomemo_domain::ArchiveMatches;
use repomemo_domain::{
    ArchiveFileReview, ArchiveMilestone, ArchiveOccurrence, ArchivePerson, ArchiveProject, ArchiveProjectUpdate,
    ArchiveRecurring, ArchiveReference, ArchiveTaskComment, ArchiveTaskExtra, ArchiveTaskView, ArchiveTypedLink,
    ArchiveUpdateLink, ArchiveWork, ArchiveWorkflowState, BUILTIN_STATE_CATEGORIES, LABEL_COLOR_NAMES,
};

fn archive_person(user: SharedUser) -> ArchivePerson {
    ArchivePerson {
        name: user.display_name,
        email: user.email,
    }
}

fn credit(person: &ArchivePerson) -> String {
    match person.email.as_deref().filter(|email| !email.is_empty()) {
        Some(email) => format!("{} <{email}>", person.name),
        None => person.name.clone(),
    }
}

fn with_note(text: &str, note: &str) -> String {
    if text.trim().is_empty() {
        note.to_owned()
    } else {
        format!("{}\n\n{note}", text.trim_end())
    }
}

impl StorageEngine {
    /// Everything the workspace has from the 0.7 line, for an archive.
    pub(crate) async fn export_work(&self, workspace_id: &str) -> Result<ArchiveWork> {
        let task_counter: i64 = self
            .db
            .read("SELECT COALESCE((SELECT last_number FROM workspace_task_counters WHERE workspace_id = ?1), 0)")
            .bind(workspace_id)
            .scalar()
            .await?;
        let mut all_projects = Vec::new();
        for status in ["active", "on_hold", "done", "archived"] {
            all_projects.extend(self.list_projects(workspace_id, Some(status)).await?);
        }
        all_projects.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
        let reference = |reference: repomemo_domain::ProjectReference| ArchiveReference {
            kind: reference.kind,
            target_id: reference.target_id,
            note: reference.note,
            added_by: reference.added_by.map(archive_person),
            created_at: reference.created_at,
        };
        let mut projects = Vec::new();
        let mut milestones = Vec::new();
        let mut updates = Vec::new();
        for project in all_projects {
            let references = self
                .list_project_references(&project.id)
                .await?
                .into_iter()
                .map(reference)
                .collect();
            for milestone in self.list_milestones(&project.id).await? {
                milestones.push(ArchiveMilestone {
                    id: milestone.id,
                    project_id: milestone.project_id,
                    name: milestone.name,
                    description: milestone.description,
                    due_date: milestone.due_date,
                    completion_rule: milestone.completion_rule,
                    completed_at: milestone.completed_at,
                    created_at: milestone.created_at,
                    updated_at: milestone.updated_at,
                });
            }
            for update in self
                .list_project_updates(&project.id, true, 1_000)
                .await?
                .into_iter()
                .rev()
            {
                updates.push(ArchiveProjectUpdate {
                    id: update.id,
                    project_id: update.project_id,
                    author: update.author.map(archive_person),
                    health: update.health,
                    summary: update.summary,
                    reason: update.reason,
                    snapshot: update.snapshot,
                    changes: update.changes,
                    links: update
                        .links
                        .into_iter()
                        .map(|link| ArchiveUpdateLink {
                            kind: link.kind,
                            target_id: link.target_id,
                            label: link.label,
                        })
                        .collect(),
                    created_at: update.created_at,
                    retracted_at: update.retracted_at,
                });
            }
            projects.push(ArchiveProject {
                id: project.id,
                name: project.name,
                goal: project.goal,
                status: project.status,
                owner: project.owner.map(archive_person),
                created_by: project.created_by.map(archive_person),
                target_date: project.target_date,
                archived_at: project.archived_at,
                created_at: project.created_at,
                updated_at: project.updated_at,
                references,
            });
        }
        let labels = self
            .list_task_labels(workspace_id)
            .await?
            .into_iter()
            .map(|label| repomemo_domain::ArchiveLabel {
                id: label.id,
                name: label.name,
                color: label.color,
            })
            .collect();
        let mut file_labels: Vec<repomemo_domain::ArchiveFileLabels> = Vec::new();
        for (artifact_id, label_id, _) in self.workspace_artifact_labels(workspace_id).await? {
            match file_labels.last_mut() {
                Some(file) if file.artifact_id == artifact_id => file.label_ids.push(label_id),
                _ => file_labels.push(repomemo_domain::ArchiveFileLabels {
                    artifact_id,
                    label_ids: vec![label_id],
                }),
            }
        }
        let workflow_states = self
            .list_workflow_states(workspace_id)
            .await?
            .into_iter()
            .filter(|state| !state.builtin)
            .map(|state| ArchiveWorkflowState {
                id: state.id,
                name: state.name,
                category: state.category,
                position: state.position,
            })
            .collect();
        let mut task_extras = Vec::new();
        for task in self.list_collaboration_tasks(workspace_id).await? {
            let references = self
                .list_task_references(&task.id)
                .await?
                .into_iter()
                .map(|found| ArchiveReference {
                    kind: found.kind,
                    target_id: found.target_id,
                    note: found.note,
                    added_by: found.added_by.map(archive_person),
                    created_at: found.created_at,
                })
                .collect();
            let comments = self
                .list_task_comments(&task.id)
                .await?
                .into_iter()
                .map(|comment| ArchiveTaskComment {
                    author: comment.author.map_or_else(
                        || ArchivePerson {
                            name: "Former member".to_owned(),
                            email: None,
                        },
                        archive_person,
                    ),
                    body: comment.body,
                    created_at: comment.created_at,
                    updated_at: comment.updated_at,
                })
                .collect();
            let (blocked_by, _) = self.list_task_dependencies(&task.id).await?;
            task_extras.push(ArchiveTaskExtra {
                number: task.number,
                project_id: task.project_id,
                milestone_id: task.milestone_id,
                parent_task_id: task.parent_task_id,
                label_ids: task.labels.into_iter().map(|label| label.id).collect(),
                state_id: (!BUILTIN_STATE_CATEGORIES.contains(&task.state_id.as_str())).then_some(task.state_id),
                references,
                comments,
                blocked_by: blocked_by.into_iter().map(|link| link.blocker.id).collect(),
                task_id: task.id,
            });
        }
        let mut recurring = Vec::new();
        for schedule in self.list_recurring_tasks(workspace_id).await? {
            let occurrences = self
                .list_recurring_occurrences(&schedule.id, 100_000)
                .await?
                .into_iter()
                .rev()
                .map(|occurrence| ArchiveOccurrence {
                    occurrence_date: occurrence.occurrence_date,
                    outcome: occurrence.outcome,
                    task_id: occurrence.task_id,
                    created_at: schedule.created_at.clone(),
                })
                .collect();
            recurring.push(ArchiveRecurring {
                id: schedule.id,
                title: schedule.title,
                description: schedule.description,
                priority: schedule.priority,
                assignee: schedule.assignee.map(archive_person),
                project_id: schedule.project_id,
                due_after_days: schedule.due_after_days,
                schedule: schedule.schedule,
                missed_policy: schedule.missed_policy,
                status: schedule.status,
                created_at: schedule.created_at,
                updated_at: schedule.updated_at,
                stopped_at: schedule.stopped_at,
                occurrences,
            });
        }
        let typed_links = self
            .db
            .read(
                "SELECT from_type, from_id, to_type, to_id, relation_type, created_at FROM links \
                 WHERE workspace_id = ?1 AND relation_type <> 'cites' AND created_by <> 'front_matter' \
                   AND from_type IN ('artifact', 'memory_card') AND to_type IN ('artifact', 'memory_card') \
                 ORDER BY created_at, id",
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String, String, String, String)>()
            .await?
            .into_iter()
            .map(
                |(from_kind, from_id, to_kind, to_id, relation, created_at)| ArchiveTypedLink {
                    from_kind,
                    from_id,
                    to_kind,
                    to_id,
                    relation,
                    created_at,
                },
            )
            .collect();
        let mut file_reviews: Vec<ArchiveFileReview> = self
            .review_assignments(workspace_id)
            .await?
            .into_iter()
            .filter(|((kind, _), _)| kind == "evidence")
            .map(|((_, artifact_id), found)| ArchiveFileReview {
                artifact_id,
                review: archive_review(found),
            })
            .collect();
        file_reviews.sort_by(|a, b| a.artifact_id.cmp(&b.artifact_id));
        let task_views = self
            .list_task_views(workspace_id, "")
            .await?
            .into_iter()
            .map(|view| ArchiveTaskView {
                name: view.name,
                query: view.query,
            })
            .collect();
        Ok(ArchiveWork {
            typed_links,
            file_reviews,
            task_views,
            task_counter,
            projects,
            milestones,
            labels,
            file_labels,
            workflow_states,
            task_extras,
            recurring,
            updates,
            glossary: self
                .list_glossary(workspace_id, true)
                .await?
                .into_iter()
                .map(|term| repomemo_domain::ArchiveGlossaryTerm {
                    term: term.term,
                    synonyms: term.synonyms,
                    definition: term.definition,
                })
                .collect(),
        })
    }

    /// A person of the archive as a member of the new workspace, by address; none when nobody here has it.
    async fn member_by_email(&self, workspace_id: &str, person: &ArchivePerson) -> Result<Option<String>> {
        let Some(email) = person.email.as_deref().filter(|email| !email.is_empty()) else {
            return Ok(None);
        };
        let Some(user) = self.find_user_by_email(email).await? else {
            return Ok(None);
        };
        Ok(self
            .workspace_role_for_user(&user.id, workspace_id)
            .await?
            .map(|_| user.id))
    }

    /// Writes the work section into the new workspace, inside the import's transaction. `task_ids`, `artifact_ids` and `card_ids`
    /// take the archive's ids to the new ones; a citation whose target is not among them is left out.
    #[expect(
        clippy::too_many_arguments,
        reason = "CPLX-4: the import's transaction and its tables of old to new ids"
    )]
    pub(crate) async fn import_work(
        &self,
        tx: &mut db::Tx,
        workspace_id: &str,
        importer: &str,
        work: &ArchiveWork,
        known: &ArchiveMatches,
        artifact_ids: &HashMap<String, String>,
        task_ids: &HashMap<String, String>,
        card_ids: &HashMap<String, String>,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut label_map = by_archive_id(&known.labels);
        for label in &work.labels {
            let id = Uuid::new_v4().to_string();
            let color = if LABEL_COLOR_NAMES.contains(&label.color.as_str()) {
                label.color.as_str()
            } else {
                "gray"
            };
            tx.query(
                "INSERT INTO task_labels (id, workspace_id, name, name_key, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(&label.name)
            .bind(label.name.to_lowercase())
            .bind(color)
            .bind(&now)
            .execute()
            .await?;
            label_map.insert(label.id.as_str(), id);
        }
        for file in &work.file_labels {
            let Some(artifact_id) = artifact_ids.get(&file.artifact_id) else {
                continue;
            };
            for label_id in file.label_ids.iter().filter_map(|id| label_map.get(id.as_str())) {
                tx.query(
                    "INSERT INTO artifact_labels (artifact_id, label_id, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
                )
                .bind(artifact_id)
                .bind(label_id)
                .bind(&now)
                .execute()
                .await?;
            }
        }
        for term in &work.glossary {
            // A name the new workspace already has is left as it is.
            self.insert_imported_term(tx, workspace_id, term, &now).await?;
        }
        let mut state_map = by_archive_id(&known.states);
        for state in &work.workflow_states {
            let id = Uuid::new_v4().to_string();
            tx.query(
                "INSERT INTO workflow_states (id, workspace_id, name, name_key, category, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(&state.name)
            .bind(state.name.to_lowercase())
            .bind(&state.category)
            .bind(state.position)
            .bind(&now)
            .execute()
            .await?;
            state_map.insert(state.id.as_str(), id);
        }
        let target = |reference: &ArchiveReference| -> Option<String> {
            match reference.kind.as_str() {
                "memory_card" => card_ids.get(&reference.target_id).cloned(),
                _ => artifact_ids.get(&reference.target_id).cloned(),
            }
        };
        let kind_of = |reference: &ArchiveReference| {
            if reference.kind == "memory_card" {
                "memory_card"
            } else {
                "evidence"
            }
        };

        let mut project_map = by_archive_id(&known.projects);
        for project in &work.projects {
            let id = Uuid::new_v4().to_string();
            let mut owner = None;
            let mut goal = project.goal.clone();
            if let Some(person) = &project.owner {
                owner = self.member_by_email(workspace_id, person).await?;
                if owner.is_none() {
                    goal = with_note(&goal, &format!("Owner in the exported workspace: {}.", credit(person)));
                }
            }
            tx.query(
                "INSERT INTO workspace_projects (id, workspace_id, name, goal, status, owner_user_id, created_by_user_id, target_date, archived_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(&project.name)
            .bind(goal)
            .bind(&project.status)
            .bind(owner)
            .bind(importer)
            .bind(&project.target_date)
            .bind(&project.archived_at)
            .bind(&project.created_at)
            .bind(&project.updated_at)
            .execute()
            .await?;
            for reference in &project.references {
                let Some(target_id) = target(reference) else { continue };
                tx.query(
                    "INSERT INTO project_references (id, project_id, workspace_id, kind, target_id, note, added_by_user_id, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ON CONFLICT DO NOTHING",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(&id)
                .bind(workspace_id)
                .bind(kind_of(reference))
                .bind(target_id)
                .bind(&reference.note)
                .bind(importer)
                .bind(&reference.created_at)
                .execute()
                .await?;
            }
            project_map.insert(project.id.as_str(), id);
        }
        let mut milestone_map = by_archive_id(&known.milestones);
        for milestone in &work.milestones {
            let Some(project_id) = project_map.get(milestone.project_id.as_str()) else {
                continue;
            };
            let id = Uuid::new_v4().to_string();
            tx.query(
                "INSERT INTO project_milestones (id, project_id, workspace_id, name, description, due_date, completion_rule, completed_at, created_by_user_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )
            .bind(&id)
            .bind(project_id)
            .bind(workspace_id)
            .bind(&milestone.name)
            .bind(&milestone.description)
            .bind(&milestone.due_date)
            .bind(&milestone.completion_rule)
            .bind(&milestone.completed_at)
            .bind(importer)
            .bind(&milestone.created_at)
            .bind(&milestone.updated_at)
            .execute()
            .await?;
            milestone_map.insert(milestone.id.as_str(), id);
        }

        // Tasks: where each belongs, what it carries, what it cites, what was said about it and what blocks it.
        for extra in &work.task_extras {
            let Some(task_id) = task_ids.get(&extra.task_id) else {
                continue;
            };
            tx.query("UPDATE workspace_tasks SET project_id = ?2, milestone_id = ?3, state_id = ?4, parent_task_id = ?5 WHERE id = ?1")
                .bind(task_id)
                .bind(extra.project_id.as_deref().and_then(|id| project_map.get(id)))
                .bind(extra.milestone_id.as_deref().and_then(|id| milestone_map.get(id)))
                .bind(extra.state_id.as_deref().and_then(|id| state_map.get(id)))
                .bind(extra.parent_task_id.as_deref().and_then(|id| task_ids.get(id)))
                .execute()
                .await?;
            for label in &extra.label_ids {
                if let Some(label_id) = label_map.get(label.as_str()) {
                    tx.query(
                        "INSERT INTO task_label_links (task_id, label_id, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
                    )
                    .bind(task_id)
                    .bind(label_id)
                    .bind(&now)
                    .execute()
                    .await?;
                }
            }
            for reference in &extra.references {
                let Some(target_id) = target(reference) else { continue };
                tx.query(
                    "INSERT INTO task_references (id, task_id, workspace_id, kind, target_id, note, added_by_user_id, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ON CONFLICT DO NOTHING",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(task_id)
                .bind(workspace_id)
                .bind(kind_of(reference))
                .bind(target_id)
                .bind(&reference.note)
                .bind(importer)
                .bind(&reference.created_at)
                .execute()
                .await?;
            }
            for comment in &extra.comments {
                tx.query(
                    "INSERT INTO task_comments (id, task_id, workspace_id, author_user_id, body, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(task_id)
                .bind(workspace_id)
                .bind(importer)
                .bind(with_note(
                    &comment.body,
                    &format!("(Written by {} in the exported workspace.)", credit(&comment.author)),
                ))
                .bind(&comment.created_at)
                .bind(&comment.updated_at)
                .execute()
                .await?;
            }
            for blocker in &extra.blocked_by {
                let Some(blocker_id) = task_ids.get(blocker) else {
                    continue;
                };
                if blocker_id == task_id {
                    continue;
                }
                tx.query(
                    "INSERT INTO task_dependencies (id, workspace_id, blocker_task_id, blocked_task_id, created_by_user_id, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT DO NOTHING",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(workspace_id)
                .bind(blocker_id)
                .bind(task_id)
                .bind(importer)
                .bind(&now)
                .execute()
                .await?;
            }
        }
        // The single file link of an older task is one of its references too.
        tx.query(
            "INSERT INTO task_references (id, task_id, workspace_id, kind, target_id, note, added_by_user_id, created_at)
             SELECT 'file-' || id, id, workspace_id, 'evidence', artifact_id, '', created_by_user_id, created_at
             FROM workspace_tasks WHERE workspace_id = ?1 AND artifact_id IS NOT NULL ON CONFLICT DO NOTHING",
        )
        .bind(workspace_id)
        .execute()
        .await?;

        let mut linked = HashSet::new();
        for link in &work.typed_links {
            let end = |kind: &str, id: &String| match kind {
                "memory_card" => card_ids.get(id),
                "artifact" => artifact_ids.get(id),
                _ => None,
            };
            let known = link.relation != "supersedes" && TYPED_RELATIONS.contains(&link.relation.as_str());
            let (Some(from), Some(to), true) = (
                end(&link.from_kind, &link.from_id),
                end(&link.to_kind, &link.to_id),
                known,
            ) else {
                continue;
            };
            if from == to || !linked.insert((from, to, link.relation.as_str())) {
                continue;
            }
            tx.query(
                "INSERT INTO links (id, workspace_id, from_id, from_type, to_id, to_type, relation_type, confidence, \
                 created_by, metadata_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, 'user', '{}', ?8)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace_id)
            .bind(from)
            .bind(&link.from_kind)
            .bind(to)
            .bind(&link.to_kind)
            .bind(&link.relation)
            .bind(&link.created_at)
            .execute()
            .await?;
        }
        for file in &work.file_reviews {
            if let Some(artifact_id) = artifact_ids.get(&file.artifact_id) {
                self.import_review(tx, workspace_id, "evidence", artifact_id, &file.review)
                    .await?;
            }
        }
        for view in work.task_views.iter().take(MAX_VIEWS_PER_USER as usize) {
            // What a view points at has a new id here; a person it names does not come along.
            let mut query = view.query.clone();
            let same_or = |id: Option<String>, new: &dyn Fn(&str) -> Option<String>| {
                id.and_then(|id| if id == "none" { Some(id) } else { new(&id) })
            };
            query.project_id = same_or(query.project_id, &|id| project_map.get(id).cloned());
            query.milestone_id = same_or(query.milestone_id, &|id| milestone_map.get(id).cloned());
            query.label_id = query.label_id.and_then(|id| label_map.get(id.as_str()).cloned());
            query.state_id = query.state_id.and_then(|id| match state_map.get(id.as_str()) {
                Some(new) => Some(new.clone()),
                None => BUILTIN_STATE_CATEGORIES.contains(&id.as_str()).then_some(id),
            });
            query.assignee = query.assignee.filter(|who| matches!(who.as_str(), "me" | "none"));
            tx.query(
                "INSERT INTO saved_task_views (id, workspace_id, owner_user_id, name, query_json, shared, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace_id)
            .bind(importer)
            .bind(&view.name)
            .bind(serde_json::to_string(&query)?)
            .bind(&now)
            .execute()
            .await?;
        }

        // Schedules always come back paused (or stopped); what they looked at before is kept as history.
        let yesterday = (Utc::now() - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        for recurring in &work.recurring {
            let id = Uuid::new_v4().to_string();
            let mut description = recurring.description.clone();
            let assignee = match &recurring.assignee {
                Some(person) => {
                    let found = self.member_by_email(workspace_id, person).await?;
                    if found.is_none() {
                        description = with_note(
                            &description,
                            &format!("Assigned in the exported workspace to {}.", credit(person)),
                        );
                    }
                    found
                }
                None => None,
            };
            let status = if recurring.status == "stopped" {
                "stopped"
            } else {
                "paused"
            };
            tx.query(
                "INSERT INTO recurring_tasks (id, workspace_id, title, description, priority, assignee_user_id, project_id, due_after_days,
                    schedule_kind, interval_count, weekday, day_of_month, start_date, missed_policy, status, processed_through,
                    created_by_user_id, created_at, updated_at, stopped_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(&recurring.title)
            .bind(description)
            .bind(&recurring.priority)
            .bind(assignee)
            .bind(recurring.project_id.as_deref().and_then(|project| project_map.get(project)))
            .bind(recurring.due_after_days)
            .bind(&recurring.schedule.kind)
            .bind(recurring.schedule.interval)
            .bind(recurring.schedule.weekday)
            .bind(recurring.schedule.day_of_month)
            .bind(&recurring.schedule.start_date)
            .bind(&recurring.missed_policy)
            .bind(status)
            .bind(&yesterday)
            .bind(importer)
            .bind(&recurring.created_at)
            .bind(&recurring.updated_at)
            .bind(&recurring.stopped_at)
            .execute()
            .await?;
            for occurrence in &recurring.occurrences {
                tx.query(
                    "INSERT INTO recurring_occurrences (recurring_id, occurrence_date, outcome, task_id, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO NOTHING",
                )
                .bind(&id)
                .bind(&occurrence.occurrence_date)
                .bind(if occurrence.outcome == "created" {
                    "created"
                } else {
                    "skipped"
                })
                .bind(occurrence.task_id.as_deref().and_then(|task| task_ids.get(task)))
                .bind(&occurrence.created_at)
                .execute()
                .await?;
            }
        }

        // Updates come back as records: the person who wrote each is named in its text, and the health stays the one they chose.
        for update in &work.updates {
            let Some(project_id) = project_map.get(update.project_id.as_str()) else {
                continue;
            };
            let id = Uuid::new_v4().to_string();
            let mut snapshot = update.snapshot.clone();
            for milestone in &mut snapshot.milestones {
                if let Some(new_id) = milestone_map.get(milestone.id.as_str()) {
                    milestone.id = new_id.clone();
                }
            }
            let reason = match &update.author {
                Some(person) => with_note(
                    &update.reason,
                    &format!("(Published by {} in the exported workspace.)", credit(person)),
                ),
                None => update.reason.clone(),
            };
            tx.query(
                "INSERT INTO project_updates (id, project_id, workspace_id, author_user_id, health, summary, reason, snapshot_json, changes_json, created_at, retracted_at)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )
            .bind(&id)
            .bind(project_id)
            .bind(workspace_id)
            .bind(&update.health)
            .bind(&update.summary)
            .bind(reason)
            .bind(serde_json::to_string(&snapshot)?)
            .bind(serde_json::to_string(&update.changes)?)
            .bind(&update.created_at)
            .bind(&update.retracted_at)
            .execute()
            .await?;
            for link in &update.links {
                let new_target = match link.kind.as_str() {
                    "milestone" => milestone_map.get(link.target_id.as_str()).cloned(),
                    "task" => task_ids.get(&link.target_id).cloned(),
                    "memory_card" => card_ids.get(&link.target_id).cloned(),
                    _ => artifact_ids.get(&link.target_id).cloned(),
                };
                let Some(new_target) = new_target else { continue };
                tx.query("INSERT INTO project_update_links (update_id, kind, target_id, label) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING")
                    .bind(&id)
                    .bind(match link.kind.as_str() {
                        "milestone" | "task" | "memory_card" => link.kind.as_str(),
                        _ => "evidence",
                    })
                    .bind(new_target)
                    .bind(&link.label)
                    .execute()
                    .await?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_server_keeps_its_records_and_a_workspace_travels(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;

            // Settings, sealed events and the figures of System.
            storage.set_system_setting("allow_registration", &serde_json::json!(false), Some(&user)).await.unwrap();
            assert_eq!(storage.list_system_settings().await.unwrap()[0].updated_by.as_ref().unwrap().id, user);
            storage.record_system_event(Some(&user), "identity_test", "One").await.unwrap();
            storage.record_system_event(None, "other", "Two").await.unwrap();
            let checked = storage.verify_audit_chain().await.unwrap();
            assert_eq!((checked.checked, checked.first_break), (2, None));
            assert_eq!(storage.list_system_events(5).await.unwrap().len(), 2);
            assert_eq!(storage.count_system_events_scoped(None, None, true).await.unwrap(), 1);
            assert_eq!(storage.system_statistics().await.unwrap().user_count, 1);
            assert!(!storage.list_system_users().await.unwrap()[0].two_step);
            assert_eq!(storage.system_workspace_usage("2026-01-01").await.unwrap()[0].artifact_count, 1);
            assert!(storage.list_all_jobs_page(Some("failed"), Some("none"), 5).await.unwrap().0.is_empty());

            // Mail and webhooks.
            storage.enqueue_mail("a@example.com", "Hello", "Body", "test").await.unwrap();
            let taken = storage.claim_due_mail(5).await.unwrap();
            assert!(storage.claim_due_mail(5).await.unwrap().is_empty());
            storage.mark_mail_sent(&taken[0].id).await.unwrap();
            assert_eq!(storage.mail_outbox_counts().await.unwrap().sent_last_day, 1);
            let (endpoint, _) = storage
                .create_outbound_endpoint(&workspace, "Hook", "https://example.com/x", &["ping".to_owned()], &user)
                .await
                .unwrap();
            storage.enqueue_outbound_ping(&endpoint.id).await.unwrap();
            let due = storage.due_outbound_deliveries(5).await.unwrap();
            storage.record_outbound_attempt(&due[0], Some(200), None).await.unwrap();
            assert_eq!(storage.list_outbound_deliveries(&endpoint.id, 5).await.unwrap()[0].status, "delivered");

            // An archive read back into another workspace of the same server.
            let project = crate::NewProject { name: "Launch".into(), status: "active".into(), ..Default::default() };
            storage.create_project(&workspace, &user, project).await.unwrap();
            let task = crate::NewCollaborationTask {
                title: "First".into(), status: "open".into(), priority: "low".into(), artifact_id: Some(file), ..Default::default()
            };
            storage.create_collaboration_task(&workspace, &user, task).await.unwrap();
            let card = storage.create_memory_card(&workspace, "Harbour", "Six", "user", None, &[]).await.unwrap();
            let file = storage.list_artifacts(&workspace).await.unwrap()[0].id.clone();
            storage.add_typed_link(&workspace, ("card", &card.id), ("file", &file), "implements", "user").await.unwrap();
            storage
                .set_review_assignment(&workspace, "evidence", &file, Some(&user), Some("2027-01-01"), &user)
                .await
                .unwrap();
            let label = storage.create_task_label(&workspace, "Urgent", "red").await.unwrap();
            let query = repomemo_domain::TaskQuery { label_id: Some(label.id.clone()), ..Default::default() };
            let view = storage.create_task_view(&workspace, &user, "Now", &query).await.unwrap();
            storage.create_task_view(&workspace, &user, "Mine alone", &query).await.unwrap();
            storage.set_task_view_sharing(&view.id, true).await.unwrap();
            let data = storage.export_workspace_data(&workspace).await.unwrap();
            let copy = storage.create_workspace("Copy").await.unwrap().id;
            storage.import_workspace_data(&copy, &user, &data).await.unwrap();
            let tasks = storage.list_collaboration_tasks(&copy).await.unwrap();
            assert_eq!((tasks[0].key.as_str(), tasks[0].title.as_str()), ("T-1", "First"));
            assert_eq!(storage.list_task_references(&tasks[0].id).await.unwrap().len(), 1);
            assert_eq!(storage.list_projects(&copy, None).await.unwrap()[0].name, "Launch");

            // Out again, it is the same workspace.
            let again = storage.export_workspace_data(&copy).await.unwrap();
            assert_eq!(serde_json::to_value(again.counts(0)).unwrap(), serde_json::to_value(data.counts(0)).unwrap());
            assert_eq!((again.work.typed_links.len(), again.work.typed_links[0].relation.as_str()), (1, "implements"));
            assert_eq!(again.work.typed_links[0].from_id, again.memory_cards[0].id);
            assert_eq!(again.work.file_reviews[0].artifact_id, again.artifacts[0].id);
            assert_eq!(again.work.file_reviews[0].review.next_review_at.as_deref(), Some("2027-01-01"));
            assert_eq!(again.work.task_views.len(), 1, "a view of one person stays theirs");
            assert_eq!(again.work.task_views[0].query.label_id.as_ref(), Some(&again.work.labels[0].id));

            // Into a workspace that has it all, nothing is added; what changed there stays, and what is new arrives (V0.12.138).
            let mut second = data.clone();
            let (known, kinds) = second.keep_new(&again);
            assert!(kinds.iter().all(|kind| (kind.new, kind.changed) == (0, 0)), "{kinds:?}");
            storage.merge_workspace_data(&copy, &user, &second, &known).await.unwrap();
            let twice = storage.export_workspace_data(&copy).await.unwrap();
            assert_eq!(serde_json::to_value(twice.counts(0)).unwrap(), serde_json::to_value(data.counts(0)).unwrap());
            assert_eq!((twice.work.typed_links.len(), twice.work.task_views.len()), (1, 1));

            storage.create_memory_card(&workspace, "Quay", "Two", "user", None, &[]).await.unwrap();
            let next = crate::NewCollaborationTask {
                title: "Second".into(), status: "open".into(), priority: "low".into(), ..Default::default()
            };
            storage.create_collaboration_task(&workspace, &user, next.clone()).await.unwrap();
            let own = crate::NewCollaborationTask { title: "Its own".into(), ..next };
            storage.create_collaboration_task(&copy, &user, own).await.unwrap();
            let mut third = storage.export_workspace_data(&workspace).await.unwrap();
            third.memory_cards.iter_mut().find(|card| card.title == "Harbour").unwrap().body_markdown = "Seven".to_owned();
            let (known, kinds) = third.keep_new(&storage.export_workspace_data(&copy).await.unwrap());
            let cards = kinds.iter().find(|kind| kind.kind == "memory_cards").unwrap();
            assert_eq!((cards.new, cards.changed, cards.changed_names[0].as_str()), (1, 1, "Harbour"));
            storage.merge_workspace_data(&copy, &user, &third, &known).await.unwrap();
            let merged = storage.export_workspace_data(&copy).await.unwrap();
            assert_eq!(merged.memory_cards.iter().find(|card| card.title == "Harbour").unwrap().body_markdown, "Six");
            assert_eq!((merged.memory_cards.len(), merged.tasks.len(), merged.work.projects.len()), (2, 3, 1));
        }
    }
}
