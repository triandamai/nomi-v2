CREATE TABLE learn_pages (
    id          SERIAL PRIMARY KEY,
    parent_id   INTEGER REFERENCES learn_pages(id) ON DELETE RESTRICT,
    title       TEXT NOT NULL DEFAULT '',
    icon        TEXT NOT NULL DEFAULT 'page',
    body        TEXT NOT NULL DEFAULT '',
    source_url  TEXT,
    position    INTEGER NOT NULL DEFAULT 0,
    version     INTEGER NOT NULL DEFAULT 1,
    updated_by  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX learn_pages_parent_pos_idx ON learn_pages (parent_id, position, id);
