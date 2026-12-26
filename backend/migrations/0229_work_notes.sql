ALTER TABLE agent_steps
    ADD COLUMN chars INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN calls_tools BOOLEAN NOT NULL DEFAULT false;
CREATE INDEX agent_steps_seat_idx ON agent_steps (agent_session_id, seq);

CREATE TABLE agent_work_notes (
    agent_session_id UUID PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    through_seq BIGINT NOT NULL,
    note TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX agent_work_notes_session_idx ON agent_work_notes (session_id);
