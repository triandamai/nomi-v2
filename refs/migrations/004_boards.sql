CREATE TABLE boards (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    template    TEXT NOT NULL,
    tiles       JSONB NOT NULL,
    version     INTEGER NOT NULL DEFAULT 1,
    made_by     INTEGER REFERENCES people(id) ON DELETE SET NULL,
    made_with   INTEGER REFERENCES agent_keys(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
