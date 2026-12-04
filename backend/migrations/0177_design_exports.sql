-- What people export from what Sora made: a deck's PDF or PowerPoint, a video's MP4. The worker has
-- the render service make each one into the attachment store; the people who can open the chat
-- download it until it runs out (30 days), and can ask for it again after that. One export per
-- version and format: asking again gives the same one, or starts one that failed over.
CREATE TABLE design_exports (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id    UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    version       INT NOT NULL,
    format        TEXT NOT NULL CHECK (format IN ('pdf', 'pptx', 'mp4')),
    requested_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    status        TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'rendering', 'ready', 'failed')),
    blob_key      TEXT,
    size_bytes    BIGINT,
    -- Why it couldn't be made, in the render service's words, and the end of the program's own output.
    error         TEXT,
    log           TEXT,
    attempts      INT NOT NULL DEFAULT 0,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at    TIMESTAMPTZ,
    ready_at      TIMESTAMPTZ,
    expires_at    TIMESTAMPTZ,
    UNIQUE (session_id, version, format)
);
CREATE INDEX design_exports_waiting_idx ON design_exports (created_at) WHERE status IN ('pending', 'rendering');
