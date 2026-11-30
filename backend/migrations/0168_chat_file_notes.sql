-- The chat's file ledger: one note per file a person attached in a chat, saying what the file
-- is, what they asked for with it, and what the crew did or found. Agents only see a chat's
-- latest messages in full, so without this a file uploaded early in a long chat (and the answer
-- it got) fades into the running summary. Every agent is shown the chat's files with their notes.
--
-- Written by the memory worker once the crew has answered the message that carried the file
-- (one model call per message, shared by its files). A failed call leaves `outcome` null and
-- counts the attempt; the note is retried a few times, then the file is listed without it.
CREATE TABLE chat_file_notes (
    attachment_id   UUID PRIMARY KEY REFERENCES attachments(id) ON DELETE CASCADE,
    session_id      UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    message_id      UUID NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    about           TEXT,
    ask             TEXT,
    outcome         TEXT,
    attempts        INT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX chat_file_notes_session ON chat_file_notes (session_id);
CREATE INDEX attachments_in_chat ON attachments (session_id, created_at) WHERE session_id IS NOT NULL;
