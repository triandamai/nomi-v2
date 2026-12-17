-- User-configured Generative UI sources (Settings > Gen UI source): a markdown component
-- catalog, a documentation URL, or an llms.txt URL, fetched and cached on save. At most one
-- source per user is selected at a time and injected into every agent's turn prompt.
CREATE TABLE gen_ui_sources (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('markdown', 'url', 'llms_txt')),
    source_url  TEXT,
    content     TEXT NOT NULL,
    selected    BOOLEAN NOT NULL DEFAULT false,
    fetched_at  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX gen_ui_sources_user_idx ON gen_ui_sources (user_id, created_at DESC);
CREATE UNIQUE INDEX gen_ui_sources_one_selected ON gen_ui_sources (user_id) WHERE selected;

ALTER TABLE support_keys
    ADD COLUMN IF NOT EXISTS gen_ui_source_type TEXT NOT NULL DEFAULT 'markdown'
        CHECK (gen_ui_source_type IN ('markdown', 'llms_txt', 'url')),
    ADD COLUMN IF NOT EXISTS gen_ui_url TEXT NOT NULL DEFAULT '';

ALTER TABLE support_questions
    ADD COLUMN IF NOT EXISTS gen_ui_enabled BOOLEAN NOT NULL DEFAULT false;
