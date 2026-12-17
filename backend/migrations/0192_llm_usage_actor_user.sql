ALTER TABLE llm_usage
    ADD COLUMN IF NOT EXISTS actor_user_id UUID REFERENCES users(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS llm_usage_actor_user_idx ON llm_usage (actor_user_id)
    WHERE actor_user_id IS NOT NULL;
