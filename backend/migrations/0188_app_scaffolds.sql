-- Admin-editable app scaffolding templates per stack (sveltekit, react, vue, astro).
-- New web projects are pre-seeded from the active scaffold on creation so Koda focuses on UI and
-- features instead of writing boilerplate from scratch.
CREATE TABLE IF NOT EXISTS app_scaffolds (
    stack       TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    files       JSONB NOT NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_by  UUID REFERENCES users(id) ON DELETE SET NULL
);
