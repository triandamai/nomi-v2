-- Phase 1 Nomi Portal Chat: channels, threads, DMs, reactions, compressed media, attachments, bookmarks

CREATE TABLE chat_channels (
    id          SERIAL PRIMARY KEY,
    slug        TEXT UNIQUE,
    name        TEXT NOT NULL DEFAULT '',
    topic       TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    kind        TEXT NOT NULL DEFAULT 'public' CHECK (kind IN ('public', 'private', 'dm', 'group_dm')),
    dm_key      TEXT UNIQUE,
    project_id  INTEGER REFERENCES projects(id) ON DELETE SET NULL,
    team_id     INTEGER REFERENCES teams(id) ON DELETE SET NULL,
    is_default  BOOLEAN NOT NULL DEFAULT false,
    archived_at TIMESTAMPTZ,
    created_by  INTEGER REFERENCES members(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX chat_channels_project_uidx ON chat_channels (project_id) WHERE project_id IS NOT NULL;
CREATE UNIQUE INDEX chat_channels_team_uidx ON chat_channels (team_id) WHERE team_id IS NOT NULL;

CREATE TABLE chat_channel_members (
    channel_id           INTEGER NOT NULL REFERENCES chat_channels(id) ON DELETE CASCADE,
    member_id            INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    role                 TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('owner', 'member')),
    notify_level         TEXT NOT NULL DEFAULT 'all' CHECK (notify_level IN ('all', 'mentions', 'muted')),
    starred              BOOLEAN NOT NULL DEFAULT false,
    last_read_message_id BIGINT NOT NULL DEFAULT 0,
    last_read_at         TIMESTAMPTZ,
    joined_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (channel_id, member_id)
);

CREATE INDEX chat_channel_members_member_idx ON chat_channel_members (member_id);

CREATE TABLE chat_messages (
    id                   BIGSERIAL PRIMARY KEY,
    channel_id           INTEGER NOT NULL REFERENCES chat_channels(id) ON DELETE CASCADE,
    author_id            INTEGER REFERENCES members(id) ON DELETE SET NULL,
    bot_name             TEXT,
    parent_id            BIGINT REFERENCES chat_messages(id) ON DELETE CASCADE,
    also_sent_to_channel BOOLEAN NOT NULL DEFAULT false,
    reply_count          INTEGER NOT NULL DEFAULT 0,
    last_reply_at        TIMESTAMPTZ,
    body                 TEXT NOT NULL DEFAULT '',
    body_tsv             TSVECTOR GENERATED ALWAYS AS (to_tsvector('simple', coalesce(body, ''))) STORED,
    metadata             JSONB NOT NULL DEFAULT '{}'::jsonb,
    pinned_at            TIMESTAMPTZ,
    pinned_by            INTEGER REFERENCES members(id) ON DELETE SET NULL,
    edited_at            TIMESTAMPTZ,
    deleted_at           TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX chat_messages_channel_idx ON chat_messages (channel_id, id DESC);
CREATE INDEX chat_messages_parent_idx ON chat_messages (parent_id, id ASC) WHERE parent_id IS NOT NULL;
CREATE INDEX chat_messages_pinned_idx ON chat_messages (channel_id, pinned_at DESC) WHERE pinned_at IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX chat_messages_tsv_idx ON chat_messages USING GIN (body_tsv);

CREATE TABLE chat_reactions (
    message_id BIGINT NOT NULL REFERENCES chat_messages(id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    emoji      TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (message_id, member_id, emoji)
);

CREATE TABLE chat_media (
    id               BIGSERIAL PRIMARY KEY,
    channel_id       INTEGER NOT NULL REFERENCES chat_channels(id) ON DELETE CASCADE,
    uploaded_by      INTEGER REFERENCES members(id) ON DELETE SET NULL,
    filename         TEXT NOT NULL DEFAULT 'image.webp',
    mime_type        TEXT NOT NULL,
    width            INTEGER,
    height           INTEGER,
    original_bytes   INTEGER NOT NULL DEFAULT 0,
    compressed_bytes INTEGER NOT NULL DEFAULT 0,
    sha256           TEXT NOT NULL,
    data             BYTEA NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX chat_media_channel_idx ON chat_media (channel_id, created_at DESC);

CREATE TABLE chat_attachments (
    id              BIGSERIAL PRIMARY KEY,
    message_id      BIGINT NOT NULL REFERENCES chat_messages(id) ON DELETE CASCADE,
    channel_id      INTEGER NOT NULL REFERENCES chat_channels(id) ON DELETE CASCADE,
    media_id        BIGINT REFERENCES chat_media(id) ON DELETE SET NULL,
    project_file_id INTEGER REFERENCES project_files(id) ON DELETE SET NULL,
    title           TEXT NOT NULL,
    url             TEXT NOT NULL,
    mime_type       TEXT NOT NULL DEFAULT '',
    file_kind       TEXT NOT NULL DEFAULT 'file',
    size_bytes      BIGINT,
    width           INTEGER,
    height          INTEGER,
    drive_file_id   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX chat_attachments_message_idx ON chat_attachments (message_id);
CREATE INDEX chat_attachments_channel_idx ON chat_attachments (channel_id, created_at DESC);

CREATE TABLE chat_saved_messages (
    member_id  INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    message_id BIGINT NOT NULL REFERENCES chat_messages(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (member_id, message_id)
);

ALTER TABLE notifications DROP CONSTRAINT IF EXISTS notifications_kind_check;
ALTER TABLE notifications ADD CONSTRAINT notifications_kind_check
    CHECK (kind IN ('mention', 'assign', 'comment', 'status', 'release', 'chat_mention', 'chat_dm', 'chat_reply'));
ALTER TABLE notifications ADD COLUMN IF NOT EXISTS channel_id INTEGER REFERENCES chat_channels(id) ON DELETE CASCADE;
ALTER TABLE notifications ADD COLUMN IF NOT EXISTS message_id BIGINT REFERENCES chat_messages(id) ON DELETE CASCADE;
