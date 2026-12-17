-- System soul version history (Admin-only edits & rollback for nomi-soul `.md` files)
-- and base_agent_type for user-remixed custom agents (live System Soul + Individual Soul layering).

CREATE TABLE IF NOT EXISTS system_soul_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    soul_id TEXT NOT NULL,
    version INT NOT NULL,
    raw_markdown TEXT NOT NULL,
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (soul_id, version)
);

CREATE INDEX IF NOT EXISTS system_soul_versions_soul_id_idx
    ON system_soul_versions (soul_id, version DESC);

ALTER TABLE dynamic_agents
    ADD COLUMN IF NOT EXISTS base_agent_type TEXT NULL;

CREATE INDEX IF NOT EXISTS dynamic_agents_owner_base_idx
    ON dynamic_agents (owner_user_id, base_agent_type)
    WHERE base_agent_type IS NOT NULL;
