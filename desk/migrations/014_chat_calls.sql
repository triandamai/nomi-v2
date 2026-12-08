CREATE TABLE oidc_codes (
    code_hash       TEXT PRIMARY KEY,
    user_id         INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    client_id       TEXT NOT NULL,
    redirect_uri    TEXT NOT NULL,
    nonce           TEXT,
    code_challenge  TEXT,
    scope           TEXT NOT NULL DEFAULT 'openid',
    expires_at      TIMESTAMPTZ NOT NULL,
    used_at         TIMESTAMPTZ
);

CREATE TABLE oidc_access_tokens (
    token_hash  TEXT PRIMARY KEY,
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    client_id   TEXT NOT NULL,
    expires_at  TIMESTAMPTZ NOT NULL
);

CREATE TABLE chat_calls (
    id            SERIAL PRIMARY KEY,
    channel_id    INTEGER NOT NULL REFERENCES chat_channels(id) ON DELETE CASCADE,
    meet_room_id  TEXT NOT NULL,
    meet_slug     TEXT NOT NULL,
    meet_url      TEXT NOT NULL,
    started_by    INTEGER REFERENCES members(id) ON DELETE SET NULL,
    message_id    BIGINT REFERENCES chat_messages(id) ON DELETE SET NULL,
    started_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    empty_since   TIMESTAMPTZ,
    ended_at      TIMESTAMPTZ
);
CREATE UNIQUE INDEX chat_calls_one_live ON chat_calls (channel_id) WHERE ended_at IS NULL;

CREATE TABLE chat_call_participants (
    call_id       INTEGER NOT NULL REFERENCES chat_calls(id) ON DELETE CASCADE,
    member_id     INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    joined_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    left_at       TIMESTAMPTZ,
    PRIMARY KEY (call_id, member_id)
);
