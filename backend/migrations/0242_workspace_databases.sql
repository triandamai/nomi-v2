-- The development database a project's workspace works on: its own database and login on the
-- shared server set in Admin. The row outlives the project on purpose, so a worker can still drop
-- both once the project is gone, whichever way it was deleted.
CREATE TABLE workspace_databases (
    project_id     UUID PRIMARY KEY,
    -- The database's name there, and its login's.
    name           TEXT NOT NULL,
    -- `host:port` of the shared server it's on.
    server         TEXT NOT NULL,
    -- Carries the login, so it's encrypted with the settings key and never sent to anyone.
    url_encrypted  BYTEA NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Set once it has answered with its own login.
    ready_at       TIMESTAMPTZ
);
