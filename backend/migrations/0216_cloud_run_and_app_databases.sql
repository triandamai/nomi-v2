-- Google Cloud Run hosting for published apps, and the production database each app may have.

ALTER TABLE projects
    DROP CONSTRAINT IF EXISTS projects_deploy_provider_check;

ALTER TABLE projects
    ADD CONSTRAINT projects_deploy_provider_check
        CHECK (deploy_provider IN ('shipyard', 'cloudflare', 'fly', 'cloud_run')),
    ADD COLUMN IF NOT EXISTS cloud_run_service TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS projects_cloud_run_service_idx
    ON projects (cloud_run_service)
    WHERE cloud_run_service IS NOT NULL;

ALTER TABLE project_publishes
    DROP CONSTRAINT IF EXISTS project_publishes_deploy_provider_check;

ALTER TABLE project_publishes
    ADD CONSTRAINT project_publishes_deploy_provider_check
        CHECK (deploy_provider IN ('shipyard', 'cloudflare', 'fly', 'cloud_run'));

-- A database an operator made by hand, at Sumopod, for one app and environment. The addresses
-- carry its login, so they're encrypted with the settings key and never sent back to anyone.
CREATE TABLE project_databases (
    project_id            UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    environment           TEXT NOT NULL,
    -- What the operator calls it at the provider.
    resource              TEXT NOT NULL,
    -- For the running app (transaction pooler) and for migrations (direct).
    pooler_url_encrypted  BYTEA NOT NULL,
    direct_url_encrypted  BYTEA NOT NULL,
    -- Server and database name, hashed: a database belongs to one app only.
    fingerprint           TEXT NOT NULL UNIQUE,
    created_by            UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- When both addresses last answered.
    checked_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, environment)
);
