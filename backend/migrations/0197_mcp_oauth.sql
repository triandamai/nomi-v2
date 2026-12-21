ALTER TABLE mcp_servers
    ADD COLUMN IF NOT EXISTS auth_kind TEXT NOT NULL DEFAULT 'none'
        CHECK (auth_kind IN ('none', 'oauth', 'bearer')),
    ADD COLUMN IF NOT EXISTS oauth_client_id TEXT,
    ADD COLUMN IF NOT EXISTS oauth_client_secret_encrypted BYTEA,
    ADD COLUMN IF NOT EXISTS oauth_token_endpoint TEXT,
    ADD COLUMN IF NOT EXISTS oauth_scope TEXT,
    ADD COLUMN IF NOT EXISTS access_token_encrypted BYTEA,
    ADD COLUMN IF NOT EXISTS refresh_token_encrypted BYTEA,
    ADD COLUMN IF NOT EXISTS token_expires_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS expired_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS last_used_at TIMESTAMPTZ;

CREATE TABLE IF NOT EXISTS mcp_oauth_states (
    state TEXT PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    server_id UUID REFERENCES mcp_servers(id) ON DELETE CASCADE,
    server_name TEXT NOT NULL,
    server_url TEXT NOT NULL,
    code_verifier_encrypted BYTEA NOT NULL,
    token_endpoint TEXT NOT NULL,
    client_id TEXT NOT NULL,
    client_secret_encrypted BYTEA,
    redirect_uri TEXT NOT NULL,
    scope TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS mcp_oauth_states_user_idx
    ON mcp_oauth_states (user_id, created_at);
