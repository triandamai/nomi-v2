CREATE TABLE agent_tokens (
    id           SERIAL PRIMARY KEY,
    user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    member_id    INTEGER REFERENCES members(id) ON DELETE SET NULL,
    name         TEXT NOT NULL,
    token_prefix TEXT NOT NULL,
    token_hash   TEXT NOT NULL UNIQUE,
    last_used_at TIMESTAMPTZ,
    revoked_at   TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX agent_tokens_user_idx ON agent_tokens (user_id, created_at DESC);

ALTER TABLE issues ADD COLUMN IF NOT EXISTS agent_name TEXT NOT NULL DEFAULT '';
ALTER TABLE issues ADD COLUMN IF NOT EXISTS agent_state TEXT NOT NULL DEFAULT '';
ALTER TABLE issues ADD COLUMN IF NOT EXISTS agent_note TEXT NOT NULL DEFAULT '';
ALTER TABLE issues ADD COLUMN IF NOT EXISTS agent_updated_at TIMESTAMPTZ;

CREATE TABLE issue_agent_events (
    id         BIGSERIAL PRIMARY KEY,
    issue_id   INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    member_id  INTEGER REFERENCES members(id) ON DELETE SET NULL,
    agent_name TEXT NOT NULL DEFAULT '',
    event      TEXT NOT NULL CHECK (event IN ('started', 'updated', 'pr_linked', 'completed', 'blocked', 'auto_created')),
    summary    TEXT NOT NULL DEFAULT '',
    branch     TEXT NOT NULL DEFAULT '',
    pr_url     TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX issue_agent_events_issue_idx ON issue_agent_events (issue_id, created_at DESC);
CREATE INDEX issue_agent_events_recent_idx ON issue_agent_events (created_at DESC);
