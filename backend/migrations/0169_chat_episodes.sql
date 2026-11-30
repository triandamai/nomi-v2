-- A long chat's older messages, kept as parts ("episodes"): one task each, usually a person
-- message (often with files), the crew's work and its answer. The memory worker summarises each
-- part once when it folds the chat's older messages, and never rewrites it, so the start of a
-- long chat stays as clear as its middle. This replaces the single running summary
-- (`sessions.summary`), which was rewritten from itself on every fold and lost detail each time;
-- chats summarised before keep that summary as the part before their first episode.
--
-- Every agent sees the parts (the newest in full, the oldest by title), and `read_chat_history`
-- reads a part's messages again in full.
CREATE TABLE chat_episodes (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id      UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    -- 1, 2, 3… in the order the parts happened.
    position        INT NOT NULL,
    starts_at       TIMESTAMPTZ NOT NULL,
    ends_at         TIMESTAMPTZ NOT NULL,
    message_count   INT NOT NULL,
    title           TEXT NOT NULL,
    summary         TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (session_id, position)
);
