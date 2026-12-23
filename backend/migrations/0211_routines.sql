ALTER TABLE scheduled_jobs DROP CONSTRAINT IF EXISTS scheduled_jobs_status_check;
ALTER TABLE scheduled_jobs ADD CONSTRAINT scheduled_jobs_status_check
    CHECK (status IN ('active', 'paused', 'cancelled', 'completed'));
ALTER TABLE scheduled_jobs DROP CONSTRAINT IF EXISTS scheduled_jobs_recurrence_check;
ALTER TABLE scheduled_jobs ADD CONSTRAINT scheduled_jobs_recurrence_check
    CHECK (recurrence IN ('daily', 'weekdays', 'weekly', 'monthly'));
ALTER TABLE scheduled_jobs ADD COLUMN quiet BOOLEAN NOT NULL DEFAULT false;

CREATE TABLE routine_runs (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id               UUID NOT NULL REFERENCES scheduled_jobs(id) ON DELETE CASCADE,
    trigger              TEXT NOT NULL CHECK (trigger IN ('schedule', 'test')),
    status               TEXT NOT NULL CHECK (status IN ('queued', 'running', 'waiting', 'done', 'quiet', 'failed', 'stopped')),
    summary              TEXT,
    approval_message_id  UUID REFERENCES messages(id) ON DELETE SET NULL,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at           TIMESTAMPTZ,
    finished_at          TIMESTAMPTZ
);

CREATE INDEX routine_runs_job_idx ON routine_runs (job_id, created_at DESC);
CREATE INDEX routine_runs_queued_idx ON routine_runs (created_at) WHERE status = 'queued';
CREATE INDEX routine_runs_approval_idx ON routine_runs (approval_message_id) WHERE status = 'waiting';

ALTER TABLE notifications DROP CONSTRAINT IF EXISTS notifications_kind_check;
ALTER TABLE notifications ADD CONSTRAINT notifications_kind_check
    CHECK (kind IN ('account', 'subscription', 'quota', 'promo', 'deploy', 'project', 'routine'));
