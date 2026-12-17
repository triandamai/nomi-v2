-- Org-scoped support keys with GenUI catalog, custom KB source (markdown / llms.txt / URL),
-- signed webhook callbacks, and parent/sub chat sessions linked by external reference id.

ALTER TABLE support_keys
    ADD COLUMN org_id            UUID REFERENCES organizations(id) ON DELETE CASCADE,
    ADD COLUMN parent_session_id UUID REFERENCES sessions(id) ON DELETE SET NULL,
    ADD COLUMN gen_ui_enabled    BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN gen_ui_catalog    TEXT NOT NULL DEFAULT '',
    ADD COLUMN kb_source_type    TEXT NOT NULL DEFAULT 'kb_articles'
        CHECK (kb_source_type IN ('kb_articles', 'markdown', 'llms_txt', 'url')),
    ADD COLUMN kb_markdown       TEXT NOT NULL DEFAULT '',
    ADD COLUMN kb_url            TEXT NOT NULL DEFAULT '',
    ADD COLUMN webhook_url       TEXT NOT NULL DEFAULT '',
    ADD COLUMN webhook_secret    TEXT NOT NULL DEFAULT '';

CREATE INDEX support_keys_org_id_idx ON support_keys (org_id) WHERE org_id IS NOT NULL;

-- Parent/sub-session hierarchy so a support key owns a parent chat session and each external
-- visitor session_id gets a sub-session tied to that parent.
ALTER TABLE sessions
    ADD COLUMN parent_session_id UUID REFERENCES sessions(id) ON DELETE CASCADE,
    ADD COLUMN external_ref_id   TEXT;

CREATE INDEX sessions_parent_session_id_idx
    ON sessions (parent_session_id) WHERE parent_session_id IS NOT NULL;

CREATE UNIQUE INDEX sessions_parent_external_ref_idx
    ON sessions (parent_session_id, external_ref_id)
    WHERE parent_session_id IS NOT NULL AND external_ref_id IS NOT NULL;

-- Record the sub-session, external reference id, and generated UI payload for each ask.
ALTER TABLE support_questions
    ADD COLUMN session_id          UUID REFERENCES sessions(id) ON DELETE SET NULL,
    ADD COLUMN external_session_id TEXT,
    ADD COLUMN ui_payload          JSONB;
