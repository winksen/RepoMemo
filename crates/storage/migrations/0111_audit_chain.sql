-- Tamper-evident audit (V0.11.38): each system audit event is sealed with the hash of the one before it. `seq` is its place in
-- the chain; `actor_sealed` is the actor as sealed, so that clearing actor_user_id when an account is deleted is not read as
-- tampering. Events already stored are sealed, in the order they were written, when the next event is recorded or the chain is read.
ALTER TABLE system_audit_events ADD COLUMN seq INTEGER;
ALTER TABLE system_audit_events ADD COLUMN prev_hash TEXT;
ALTER TABLE system_audit_events ADD COLUMN hash TEXT;
ALTER TABLE system_audit_events ADD COLUMN actor_sealed TEXT;
CREATE UNIQUE INDEX IF NOT EXISTS idx_system_audit_events_seq ON system_audit_events (seq);
