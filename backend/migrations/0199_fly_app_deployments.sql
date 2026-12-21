-- Fly.io Machines hosting for user-built Nomi apps, alongside Shipyard and Cloudflare Workers for
-- Platforms.

ALTER TABLE projects
    DROP CONSTRAINT IF EXISTS projects_deploy_provider_check;

ALTER TABLE projects
    ADD CONSTRAINT projects_deploy_provider_check
        CHECK (deploy_provider IN ('shipyard', 'cloudflare', 'fly')),
    ADD COLUMN IF NOT EXISTS fly_app_name TEXT,
    ADD COLUMN IF NOT EXISTS fly_machine_id TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS projects_fly_app_name_idx
    ON projects (fly_app_name)
    WHERE fly_app_name IS NOT NULL;

ALTER TABLE project_publishes
    DROP CONSTRAINT IF EXISTS project_publishes_deploy_provider_check;

ALTER TABLE project_publishes
    ADD CONSTRAINT project_publishes_deploy_provider_check
        CHECK (deploy_provider IN ('shipyard', 'cloudflare', 'fly'));

ALTER TABLE project_publishes
    DROP CONSTRAINT IF EXISTS project_publishes_build_runner_check;

ALTER TABLE project_publishes
    ADD CONSTRAINT project_publishes_build_runner_check
        CHECK (build_runner IS NULL OR build_runner IN ('boat', 'nirvana', 'fly', 'shipyard', 'static'));
