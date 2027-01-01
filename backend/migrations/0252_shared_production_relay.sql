-- The one Relay at Google Cloud that published apps share. Each project has a schema and logins of
-- its own inside it. Its keys are kept here, encrypted with the settings key, so setting it up
-- again never changes them: what it has stored can only be read with them.
CREATE TABLE shared_production_relay (
    id          BOOLEAN PRIMARY KEY DEFAULT true CHECK (id),
    url         TEXT,
    keys        BYTEA NOT NULL,
    version     TEXT NOT NULL,
    state       TEXT NOT NULL CHECK (state IN ('creating', 'ready', 'failed')),
    step        TEXT,
    error       TEXT,
    updated_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

COMMENT ON COLUMN project_databases.resource IS 'What it is called at the provider: by the operator, or by Nomi for one it made itself.';
