CREATE TABLE IF NOT EXISTS session_design_feedback (
    session_id UUID PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
    agent_type TEXT NOT NULL,
    locked JSONB NOT NULL DEFAULT '[]'::jsonb,
    entries JSONB NOT NULL DEFAULT '[]'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
