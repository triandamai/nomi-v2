CREATE TABLE agent_steps (
    seq BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    agent_session_id UUID NOT NULL,
    agent_type TEXT NOT NULL,
    turn_job_id UUID NOT NULL,
    starts_run BOOLEAN NOT NULL DEFAULT false,
    messages JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX agent_steps_turn_idx ON agent_steps (turn_job_id, agent_session_id, seq);
CREATE INDEX agent_steps_session_idx ON agent_steps (session_id);
CREATE INDEX agent_steps_age_idx ON agent_steps (created_at);

ALTER TABLE turn_jobs
    ADD COLUMN lease_until TIMESTAMPTZ,
    ADD COLUMN attempts INT NOT NULL DEFAULT 0,
    ADD COLUMN reply_message_id UUID REFERENCES messages(id) ON DELETE SET NULL;
CREATE INDEX turn_jobs_reply_idx ON turn_jobs (reply_message_id) WHERE reply_message_id IS NOT NULL;

ALTER TABLE agent_delegations
    ADD COLUMN lease_until TIMESTAMPTZ,
    ADD COLUMN attempts INT NOT NULL DEFAULT 0;
