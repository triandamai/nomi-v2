ALTER TABLE members ADD COLUMN can_edit_wiki BOOLEAN NOT NULL DEFAULT false;
UPDATE members SET can_edit_wiki = true WHERE is_founder = true;

ALTER TABLE users ADD COLUMN can_edit_wiki BOOLEAN NOT NULL DEFAULT false;

CREATE TABLE wiki_pages (
    id          SERIAL PRIMARY KEY,
    slug        TEXT NOT NULL UNIQUE,
    space       TEXT NOT NULL CHECK (space IN ('company', 'gtm', 'design', 'engineering')),
    audience    TEXT NOT NULL CHECK (audience IN ('everyone', 'non-technical', 'technical')),
    title       TEXT NOT NULL,
    summary     TEXT NOT NULL DEFAULT '',
    body        TEXT NOT NULL DEFAULT '',
    brain_tab   TEXT,
    position    INTEGER NOT NULL DEFAULT 0,
    updated_by  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wiki_pages_space_pos_idx ON wiki_pages (space, position, id);

CREATE TABLE wiki_revisions (
    id          BIGSERIAL PRIMARY KEY,
    page_id     INTEGER NOT NULL REFERENCES wiki_pages(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    summary     TEXT NOT NULL DEFAULT '',
    body        TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    editor_id   INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wiki_revisions_page_idx ON wiki_revisions (page_id, created_at DESC);
