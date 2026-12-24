ALTER TABLE kb_articles
    ADD COLUMN in_docs  BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN slug     TEXT NOT NULL DEFAULT gen_random_uuid()::text CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND length(slug) <= 80),
    ADD COLUMN section  TEXT NOT NULL DEFAULT '' CHECK (length(section) <= 60),
    ADD COLUMN language TEXT NOT NULL DEFAULT 'en' CHECK (language IN ('en', 'id')),
    ADD CONSTRAINT kb_articles_address UNIQUE (slug, language);

CREATE TABLE help_threads (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (kind IN ('question', 'problem', 'abuse')),
    status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'answered', 'closed')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX help_threads_user_idx ON help_threads (user_id, updated_at DESC);
CREATE INDEX help_threads_status_idx ON help_threads (status, updated_at DESC);

CREATE TABLE help_messages (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    thread_id   UUID NOT NULL REFERENCES help_threads(id) ON DELETE CASCADE,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    from_team   BOOLEAN NOT NULL DEFAULT false,
    sent_by     UUID REFERENCES users(id) ON DELETE SET NULL,
    body        TEXT NOT NULL CHECK (length(body) BETWEEN 1 AND 4000),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX help_messages_thread_idx ON help_messages (thread_id, created_at);
