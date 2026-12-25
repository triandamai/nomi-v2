ALTER TABLE llm_usage ADD COLUMN not_charged BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE turn_jobs ADD COLUMN free BOOLEAN NOT NULL DEFAULT false;
CREATE INDEX turn_jobs_free_idx ON turn_jobs (sender_channel_identity_id, created_at) WHERE free;
