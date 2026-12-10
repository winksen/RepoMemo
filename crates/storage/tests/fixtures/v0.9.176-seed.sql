-- What V0.9.176 (migrations 0001 to 0110, the last release before 0.11; there was no 0.10) had that 0.2.0 did not, added
-- to the 0.2.0 environment of `v0.2.0-seed.sql` once it has been migrated that far.

INSERT INTO workspace_projects (id, workspace_id, name, goal, status, owner_user_id, created_by_user_id, target_date, archived_at, created_at, updated_at)
VALUES ('p-returns', 'w-atlas', 'Faster returns', 'Answer a return within a day.', 'active', 'u-ada', 'u-ada', '2026-12-31', NULL, '2026-11-01T09:00:00+00:00', '2026-11-01T09:00:00+00:00');

UPDATE workspace_tasks SET project_id = 'p-returns' WHERE id = 't-check';

INSERT INTO task_labels (id, workspace_id, name, name_key, color, created_at, updated_at)
VALUES ('lb-policy', 'w-atlas', 'Policy', 'policy', 'blue', '2026-11-02T09:00:00+00:00', '2026-11-02T09:00:00+00:00');

INSERT INTO ai_usage_daily (workspace_id, day, kind, calls, refused)
VALUES ('w-atlas', '2026-11-20', 'ask', 4, 1);

INSERT INTO system_audit_events (id, created_at, actor_user_id, action, detail)
VALUES ('au-before-chain', '2026-11-21T09:00:00+00:00', 'u-ada', 'settings_changed', 'log level');
