-- Push notification subscriptions (VAPID Web Push) and per-member chat notification preferences

CREATE TABLE push_subscriptions (
    id           BIGSERIAL PRIMARY KEY,
    user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    member_id    INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    endpoint     TEXT NOT NULL UNIQUE,
    p256dh       TEXT NOT NULL,
    auth         TEXT NOT NULL,
    user_agent   TEXT NOT NULL DEFAULT '',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_used_at TIMESTAMPTZ
);

CREATE INDEX push_subscriptions_member_idx ON push_subscriptions (member_id);
CREATE INDEX push_subscriptions_user_idx ON push_subscriptions (user_id);

CREATE TABLE chat_notification_prefs (
    member_id           INTEGER PRIMARY KEY REFERENCES members(id) ON DELETE CASCADE,
    sound_enabled       BOOLEAN NOT NULL DEFAULT true,
    sound_preset        TEXT NOT NULL DEFAULT 'knock' CHECK (sound_preset IN ('knock', 'chime', 'pop', 'off')),
    notify_scope        TEXT NOT NULL DEFAULT 'all' CHECK (notify_scope IN ('all', 'mentions_dms', 'nothing')),
    mute_active_channel BOOLEAN NOT NULL DEFAULT true,
    dnd_start           TEXT,
    dnd_end             TEXT,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
