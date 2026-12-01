-- Nomi, the desk's agent: every request someone makes and what it did, so the team can see it.
CREATE TABLE agent_runs (
    id             BIGSERIAL PRIMARY KEY,
    user_id        INTEGER REFERENCES users(id) ON DELETE SET NULL,
    member_id      INTEGER REFERENCES members(id) ON DELETE SET NULL,
    prompt         TEXT NOT NULL,
    reply          TEXT NOT NULL DEFAULT '',
    steps          JSONB NOT NULL DEFAULT '[]',
    status         TEXT NOT NULL DEFAULT 'running' CHECK (status IN ('running', 'done', 'error')),
    model          TEXT NOT NULL DEFAULT '',
    input_tokens   INTEGER NOT NULL DEFAULT 0,
    output_tokens  INTEGER NOT NULL DEFAULT 0,
    cost_usd       NUMERIC(10, 4) NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at    TIMESTAMPTZ
);
CREATE INDEX agent_runs_created_idx ON agent_runs (created_at DESC);
CREATE INDEX agent_runs_user_idx ON agent_runs (user_id, created_at DESC);
