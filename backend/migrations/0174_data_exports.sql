-- "Download my data" (UU PDP Art. 13): each request for a copy of everything Nomi keeps about a
-- person. The worker builds one zip into the attachment store; it can be downloaded, signed in,
-- until expires_at (7 days), then the file and the row go.
CREATE TABLE data_exports (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status      TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'building', 'ready', 'failed')),
    blob_key    TEXT,
    size_bytes  BIGINT,
    error       TEXT,
    attempts    INT NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at  TIMESTAMPTZ,
    ready_at    TIMESTAMPTZ,
    expires_at  TIMESTAMPTZ
);
CREATE INDEX data_exports_user_idx ON data_exports (user_id, created_at DESC);
CREATE INDEX data_exports_waiting_idx ON data_exports (created_at) WHERE status IN ('pending', 'building');
