-- Values the product knows only a few of, and which no CHECK kept to those (V0.12.125).
ALTER TABLE agent_upkeep_findings ADD CHECK (kind IN ('possible_contradiction', 'unanswered_question', 'unused_playbook'));
ALTER TABLE artifact_lifecycle ADD CHECK (status IN ('active', 'needs_review', 'verified', 'outdated', 'superseded'));
ALTER TABLE artifacts ADD CHECK (type IN ('file', 'markdown_doc', 'code_file', 'issue', 'pr', 'decision', 'incident', 'runbook', 'api_spec', 'note', 'image', 'repository'));
ALTER TABLE glossary_terms ADD CHECK (state IN ('proposed', 'approved'));
ALTER TABLE identity_group_grants ADD CHECK (role IN ('owner', 'admin', 'member', 'viewer'));
ALTER TABLE indexing_jobs ADD CHECK (status IN ('pending', 'running', 'completed', 'failed', 'cancelled'));
ALTER TABLE invitations ADD CHECK (role IN ('owner', 'admin', 'member', 'viewer'));
ALTER TABLE memory_card_imported_approvals ADD CHECK (decision IN ('approved', 'withdrawn'));
ALTER TABLE recurring_tasks ADD CHECK (priority IN ('low', 'medium', 'high', 'urgent'));
ALTER TABLE review_reminders ADD CHECK (item_kind IN ('evidence', 'memory_card'));
ALTER TABLE review_snoozes ADD CHECK (item_kind IN ('evidence', 'memory_card', 'health_finding', 'upkeep'));
ALTER TABLE sources ADD CHECK (type IN ('upload', 'folder', 'git_repo', 'manual', 'connector'));
ALTER TABLE symbols ADD CHECK (kind IN ('function', 'class', 'method', 'interface', 'enum', 'route', 'endpoint', 'config', 'test', 'constant', 'variable', 'field', 'property', 'type_alias'));
ALTER TABLE workspace_tasks ADD CHECK (priority IN ('low', 'medium', 'high', 'urgent'));
ALTER TABLE workspace_tasks ADD CHECK (status IN ('open', 'in_progress', 'blocked', 'done'));
