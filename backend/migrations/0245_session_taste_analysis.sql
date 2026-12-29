CREATE TABLE IF NOT EXISTS session_taste_analyses (
    session_id UUID PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
    agent_type TEXT NOT NULL,
    content TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
