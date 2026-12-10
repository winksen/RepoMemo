-- What V0.11.113 (migrations 0001 to 0114) records that V0.9.176 did not, added to the environment of
-- `v0.9.176-seed.sql` once it has been migrated that far.

UPDATE ai_usage_daily SET tokens = 1200 WHERE workspace_id = 'w-atlas' AND day = '2026-11-20';
