-- Values the product knows only a few of, and which no CHECK kept to those (V0.12.125).
-- SQLite adds a CHECK only by making the table again, so triggers refuse the others: a new value needs both triggers made again, and a
-- table that is made again needs its triggers too.
CREATE TRIGGER closed_agent_upkeep_findings_kind_insert BEFORE INSERT ON agent_upkeep_findings WHEN NEW.kind NOT IN ('possible_contradiction', 'unanswered_question', 'unused_playbook')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: agent_upkeep_findings.kind'); END;
CREATE TRIGGER closed_agent_upkeep_findings_kind_update BEFORE UPDATE OF kind ON agent_upkeep_findings WHEN NEW.kind NOT IN ('possible_contradiction', 'unanswered_question', 'unused_playbook')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: agent_upkeep_findings.kind'); END;
CREATE TRIGGER closed_artifact_lifecycle_status_insert BEFORE INSERT ON artifact_lifecycle WHEN NEW.status NOT IN ('active', 'needs_review', 'verified', 'outdated', 'superseded')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: artifact_lifecycle.status'); END;
CREATE TRIGGER closed_artifact_lifecycle_status_update BEFORE UPDATE OF status ON artifact_lifecycle WHEN NEW.status NOT IN ('active', 'needs_review', 'verified', 'outdated', 'superseded')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: artifact_lifecycle.status'); END;
CREATE TRIGGER closed_artifacts_type_insert BEFORE INSERT ON artifacts WHEN NEW.type NOT IN ('file', 'markdown_doc', 'code_file', 'issue', 'pr', 'decision', 'incident', 'runbook', 'api_spec', 'note', 'image', 'repository')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: artifacts.type'); END;
CREATE TRIGGER closed_artifacts_type_update BEFORE UPDATE OF type ON artifacts WHEN NEW.type NOT IN ('file', 'markdown_doc', 'code_file', 'issue', 'pr', 'decision', 'incident', 'runbook', 'api_spec', 'note', 'image', 'repository')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: artifacts.type'); END;
CREATE TRIGGER closed_glossary_terms_state_insert BEFORE INSERT ON glossary_terms WHEN NEW.state NOT IN ('proposed', 'approved')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: glossary_terms.state'); END;
CREATE TRIGGER closed_glossary_terms_state_update BEFORE UPDATE OF state ON glossary_terms WHEN NEW.state NOT IN ('proposed', 'approved')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: glossary_terms.state'); END;
CREATE TRIGGER closed_identity_group_grants_role_insert BEFORE INSERT ON identity_group_grants WHEN NEW.role NOT IN ('owner', 'admin', 'member', 'viewer')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: identity_group_grants.role'); END;
CREATE TRIGGER closed_identity_group_grants_role_update BEFORE UPDATE OF role ON identity_group_grants WHEN NEW.role NOT IN ('owner', 'admin', 'member', 'viewer')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: identity_group_grants.role'); END;
CREATE TRIGGER closed_indexing_jobs_status_insert BEFORE INSERT ON indexing_jobs WHEN NEW.status NOT IN ('pending', 'running', 'completed', 'failed', 'cancelled')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: indexing_jobs.status'); END;
CREATE TRIGGER closed_indexing_jobs_status_update BEFORE UPDATE OF status ON indexing_jobs WHEN NEW.status NOT IN ('pending', 'running', 'completed', 'failed', 'cancelled')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: indexing_jobs.status'); END;
CREATE TRIGGER closed_invitations_role_insert BEFORE INSERT ON invitations WHEN NEW.role NOT IN ('owner', 'admin', 'member', 'viewer')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: invitations.role'); END;
CREATE TRIGGER closed_invitations_role_update BEFORE UPDATE OF role ON invitations WHEN NEW.role NOT IN ('owner', 'admin', 'member', 'viewer')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: invitations.role'); END;
CREATE TRIGGER closed_memory_card_imported_approvals_decision_insert BEFORE INSERT ON memory_card_imported_approvals WHEN NEW.decision NOT IN ('approved', 'withdrawn')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: memory_card_imported_approvals.decision'); END;
CREATE TRIGGER closed_memory_card_imported_approvals_decision_update BEFORE UPDATE OF decision ON memory_card_imported_approvals WHEN NEW.decision NOT IN ('approved', 'withdrawn')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: memory_card_imported_approvals.decision'); END;
CREATE TRIGGER closed_recurring_tasks_priority_insert BEFORE INSERT ON recurring_tasks WHEN NEW.priority NOT IN ('low', 'medium', 'high', 'urgent')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: recurring_tasks.priority'); END;
CREATE TRIGGER closed_recurring_tasks_priority_update BEFORE UPDATE OF priority ON recurring_tasks WHEN NEW.priority NOT IN ('low', 'medium', 'high', 'urgent')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: recurring_tasks.priority'); END;
CREATE TRIGGER closed_review_reminders_item_kind_insert BEFORE INSERT ON review_reminders WHEN NEW.item_kind NOT IN ('evidence', 'memory_card')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: review_reminders.item_kind'); END;
CREATE TRIGGER closed_review_reminders_item_kind_update BEFORE UPDATE OF item_kind ON review_reminders WHEN NEW.item_kind NOT IN ('evidence', 'memory_card')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: review_reminders.item_kind'); END;
CREATE TRIGGER closed_review_snoozes_item_kind_insert BEFORE INSERT ON review_snoozes WHEN NEW.item_kind NOT IN ('evidence', 'memory_card', 'health_finding', 'upkeep')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: review_snoozes.item_kind'); END;
CREATE TRIGGER closed_review_snoozes_item_kind_update BEFORE UPDATE OF item_kind ON review_snoozes WHEN NEW.item_kind NOT IN ('evidence', 'memory_card', 'health_finding', 'upkeep')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: review_snoozes.item_kind'); END;
CREATE TRIGGER closed_sources_type_insert BEFORE INSERT ON sources WHEN NEW.type NOT IN ('upload', 'folder', 'git_repo', 'manual', 'connector')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: sources.type'); END;
CREATE TRIGGER closed_sources_type_update BEFORE UPDATE OF type ON sources WHEN NEW.type NOT IN ('upload', 'folder', 'git_repo', 'manual', 'connector')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: sources.type'); END;
CREATE TRIGGER closed_symbols_kind_insert BEFORE INSERT ON symbols WHEN NEW.kind NOT IN ('function', 'class', 'method', 'interface', 'enum', 'route', 'endpoint', 'config', 'test', 'constant', 'variable', 'field', 'property', 'type_alias')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: symbols.kind'); END;
CREATE TRIGGER closed_symbols_kind_update BEFORE UPDATE OF kind ON symbols WHEN NEW.kind NOT IN ('function', 'class', 'method', 'interface', 'enum', 'route', 'endpoint', 'config', 'test', 'constant', 'variable', 'field', 'property', 'type_alias')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: symbols.kind'); END;
CREATE TRIGGER closed_workspace_tasks_priority_insert BEFORE INSERT ON workspace_tasks WHEN NEW.priority NOT IN ('low', 'medium', 'high', 'urgent')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: workspace_tasks.priority'); END;
CREATE TRIGGER closed_workspace_tasks_priority_update BEFORE UPDATE OF priority ON workspace_tasks WHEN NEW.priority NOT IN ('low', 'medium', 'high', 'urgent')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: workspace_tasks.priority'); END;
CREATE TRIGGER closed_workspace_tasks_status_insert BEFORE INSERT ON workspace_tasks WHEN NEW.status NOT IN ('open', 'in_progress', 'blocked', 'done')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: workspace_tasks.status'); END;
CREATE TRIGGER closed_workspace_tasks_status_update BEFORE UPDATE OF status ON workspace_tasks WHEN NEW.status NOT IN ('open', 'in_progress', 'blocked', 'done')
BEGIN SELECT RAISE(ABORT, 'CHECK constraint failed: workspace_tasks.status'); END;
