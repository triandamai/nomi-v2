-- What each person accepted of Nomi's legal documents, and when: evidence of consent under UU PDP.
-- Append-only, and deliberately without a foreign key to users, so erasing an account never
-- erases the record of what it agreed to.
CREATE TABLE legal_acceptances (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL,
    document    TEXT NOT NULL,
    version     TEXT NOT NULL,
    channel     TEXT NOT NULL,
    ip_hash     TEXT,
    accepted_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX legal_acceptances_user ON legal_acceptances (user_id, document, accepted_at DESC);

-- News and offers become opt-in for new accounts. Existing accounts keep what they had in effect:
-- those without a preferences row were treated as opted in, so they get a row saying so.
INSERT INTO user_preferences (user_id, email_promos)
SELECT u.id, true FROM users u
WHERE NOT EXISTS (SELECT 1 FROM user_preferences p WHERE p.user_id = u.id);
ALTER TABLE user_preferences ALTER COLUMN email_promos SET DEFAULT false;

-- The legal documents themselves, edited in Admin › Legal. Each document has versions; a version
-- has its text in Indonesian (binding) and English. A draft can be edited and deleted; a published
-- version never changes again (it is what people were shown and agreed to). A version published
-- as `material` asks everyone to accept the document again (`consent_key` names it in
-- legal_acceptances: terms, privacy).
CREATE TABLE legal_documents (
    slug        TEXT PRIMARY KEY CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    sort        INT NOT NULL DEFAULT 0,
    consent_key TEXT UNIQUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at  TIMESTAMPTZ
);

CREATE TABLE legal_document_versions (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug         TEXT NOT NULL REFERENCES legal_documents(slug) ON DELETE CASCADE,
    version      TEXT NOT NULL CHECK (version ~ '^[0-9]+(\.[0-9]+)*$'),
    lang         TEXT NOT NULL CHECK (lang IN ('id', 'en')),
    title        TEXT NOT NULL,
    summary      TEXT NOT NULL DEFAULT '',
    body_md      TEXT NOT NULL,
    effective_at DATE,
    material     BOOLEAN NOT NULL DEFAULT false,
    status       TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published')),
    published_at TIMESTAMPTZ,
    published_by UUID,
    updated_by   UUID,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (slug, version, lang)
);
CREATE INDEX legal_document_versions_published ON legal_document_versions (slug, published_at DESC) WHERE status = 'published';
