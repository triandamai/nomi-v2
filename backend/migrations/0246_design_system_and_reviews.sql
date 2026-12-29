CREATE TABLE IF NOT EXISTS session_design_systems (
    session_id UUID PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
    agent_type TEXT NOT NULL,
    swatches JSONB NOT NULL DEFAULT '[]'::jsonb,
    fonts JSONB NOT NULL DEFAULT '[]'::jsonb,
    content TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS design_critic_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    project_id UUID REFERENCES projects(id) ON DELETE CASCADE,
    agent_type TEXT NOT NULL,
    round INTEGER NOT NULL,
    verdict TEXT NOT NULL,
    biggest_problem TEXT,
    top_fixes JSONB NOT NULL DEFAULT '[]'::jsonb,
    whats_working JSONB NOT NULL DEFAULT '[]'::jsonb,
    could_not_check JSONB NOT NULL DEFAULT '[]'::jsonb,
    viewports_checked JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_design_critic_reviews_session_created
    ON design_critic_reviews (session_id, created_at DESC);
