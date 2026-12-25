-- A deleted project's live app. The row outlives the project, whichever way it was deleted (by its
-- people, by an admin, with a closed account), so a worker takes the app down at its provider and
-- tries again when the provider doesn't answer. Finished parts are emptied; the row goes last.
CREATE TABLE app_deletions (
    project_id         UUID PRIMARY KEY,
    cf_script_name     TEXT,
    fly_app_name       TEXT,
    cloud_run_service  TEXT,
    environments       TEXT[] NOT NULL DEFAULT '{}',
    -- Ids in Google Secret Manager, never values.
    secrets            TEXT[] NOT NULL DEFAULT '{}',
    domains            TEXT[] NOT NULL DEFAULT '{}',
    -- Made by hand at Sumopod, so an operator deletes them there and says so in Admin.
    databases          TEXT[] NOT NULL DEFAULT '{}',
    attempts           INT NOT NULL DEFAULT 0,
    retry_at           TIMESTAMPTZ,
    last_error         TEXT,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX app_deletions_due_idx ON app_deletions (retry_at);

CREATE FUNCTION enqueue_app_deletion() RETURNS trigger AS $$
DECLARE
    made_by_hand TEXT[];
BEGIN
    SELECT COALESCE(array_agg(resource ORDER BY resource), '{}') INTO made_by_hand FROM project_databases WHERE project_id = OLD.id;
    IF OLD.cf_script_name IS NULL AND OLD.fly_app_name IS NULL AND OLD.cloud_run_service IS NULL AND made_by_hand = '{}' THEN
        RETURN OLD;
    END IF;
    INSERT INTO app_deletions (project_id, cf_script_name, fly_app_name, cloud_run_service, environments, secrets, domains, databases, retry_at)
    VALUES (
        OLD.id, OLD.cf_script_name, OLD.fly_app_name, OLD.cloud_run_service,
        ARRAY(
            SELECT environment FROM project_publishes WHERE project_id = OLD.id
            UNION SELECT environment FROM project_databases WHERE project_id = OLD.id
            UNION SELECT 'production'
        ),
        -- Named as cloud_run_deploy::secret_id names them.
        CASE WHEN OLD.cloud_run_service IS NULL THEN '{}' ELSE ARRAY(
            SELECT jsonb_array_elements_text(manifest->'cloud_run'->'secrets') FROM project_publishes
            WHERE project_id = OLD.id AND jsonb_typeof(manifest->'cloud_run'->'secrets') = 'array'
            UNION SELECT 'nomi-' || replace(OLD.id::text, '-', '') || '-' || name FROM project_secrets WHERE project_id = OLD.id
            UNION SELECT 'nomi-' || replace(OLD.id::text, '-', '') || '-database-' || environment FROM project_databases WHERE project_id = OLD.id
        ) END,
        CASE WHEN OLD.cf_script_name IS NULL AND OLD.cloud_run_service IS NULL THEN '{}'
             ELSE ARRAY(SELECT hostname FROM project_domains WHERE project_id = OLD.id) END,
        made_by_hand,
        -- A publish still under way could put something up after the first look.
        CASE WHEN EXISTS (SELECT 1 FROM project_publishes WHERE project_id = OLD.id AND status = 'running')
             THEN now() + interval '30 minutes' END
    )
    ON CONFLICT (project_id) DO NOTHING;
    RETURN OLD;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER projects_enqueue_app_deletion
    BEFORE DELETE ON projects
    FOR EACH ROW EXECUTE FUNCTION enqueue_app_deletion();
