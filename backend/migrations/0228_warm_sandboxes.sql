CREATE TABLE warm_sandboxes (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider     TEXT NOT NULL,
    sandbox_id   TEXT UNIQUE,
    starter_hash TEXT NOT NULL,
    state        TEXT NOT NULL DEFAULT 'making' CHECK (state IN ('making', 'ready')),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX warm_sandboxes_ready_idx ON warm_sandboxes (provider, starter_hash, created_at) WHERE state = 'ready';

ALTER TABLE project_sandboxes
    ADD COLUMN answered_version BIGINT,
    ADD COLUMN answered_ok BOOLEAN;
