-- The crew's activity log is kept for a limited time (nomi-worker's retention loop deletes what's
-- older than the limit, 180 days unless configured): this index keeps that sweep cheap.
CREATE INDEX IF NOT EXISTS agent_events_created_at_idx ON agent_events (created_at);
