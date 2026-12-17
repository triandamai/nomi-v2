-- Cloudflare Workers for Platforms hosting for user-built Nomi apps, alongside Shipyard (which
-- continues providing dedicated production Relay + Postgres backends and shared dev Relay).

ALTER TABLE projects
    ADD COLUMN deploy_provider TEXT NOT NULL DEFAULT 'shipyard'
        CHECK (deploy_provider IN ('shipyard', 'cloudflare')),
    ADD COLUMN cf_script_name TEXT;

CREATE UNIQUE INDEX projects_cf_script_name_idx
    ON projects (cf_script_name)
    WHERE cf_script_name IS NOT NULL;

ALTER TABLE project_publishes
    ADD COLUMN deploy_provider TEXT NOT NULL DEFAULT 'shipyard'
        CHECK (deploy_provider IN ('shipyard', 'cloudflare')),
    ADD COLUMN build_runner TEXT
        CHECK (build_runner IS NULL OR build_runner IN ('boat', 'nirvana', 'shipyard', 'static')),
    ADD COLUMN artifact_key TEXT;
