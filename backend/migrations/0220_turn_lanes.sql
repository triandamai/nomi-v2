ALTER TABLE turn_jobs ADD COLUMN lane TEXT NOT NULL DEFAULT 'chat' CHECK (lane IN ('chat', 'build'));
UPDATE turn_jobs SET lane = 'build' WHERE status = 'pending' AND chat_project(session_id) IS NOT NULL;
CREATE INDEX turn_jobs_waiting_idx ON turn_jobs (lane, priority DESC, created_at) WHERE status = 'pending';
DROP INDEX turn_jobs_pending_idx;
