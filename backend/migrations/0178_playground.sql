ALTER TABLE users ADD COLUMN is_playground BOOLEAN NOT NULL DEFAULT false;
CREATE INDEX users_playground_created ON users (created_at) WHERE is_playground;

CREATE TABLE playground_visitors (
    user_id    UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    ip_hash    TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX playground_visitors_address ON playground_visitors (ip_hash, created_at);

CREATE TABLE playground_budget (
    singleton   BOOLEAN PRIMARY KEY DEFAULT true CHECK (singleton),
    used_tokens BIGINT NOT NULL DEFAULT 0 CHECK (used_tokens >= 0),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO playground_budget DEFAULT VALUES;

INSERT INTO plans (slug, name, description, monthly_tokens, price_label, features, card_tone, is_default, is_active, sort_order,
                   max_projects, max_orgs, max_org_members, max_custom_crew, max_storage_mb, custom_domain, all_models)
VALUES ('playground', 'Demo', 'The no-login demo at /play: one project, a small allowance, DeepSeek only.', 300000, '', ARRAY[]::TEXT[], 'glow', false, false, 99,
        1, 1, 1, 0, 50, false, false);

CREATE OR REPLACE FUNCTION nomi_beta_blocks(p_user UUID) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT (SELECT beta = 'closed' FROM platform_access)
        AND NOT nomi_is_staff(p_user)
        AND NOT EXISTS (SELECT 1 FROM users u WHERE u.id = p_user AND u.is_playground)
$$;
