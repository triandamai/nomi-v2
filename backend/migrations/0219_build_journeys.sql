CREATE TABLE build_journeys (
    project_id UUID PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    prompted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    first_word_at TIMESTAMPTZ,
    opened_at TIMESTAMPTZ,
    preview_at TIMESTAMPTZ,
    first_page_at TIMESTAMPTZ,
    first_version_at TIMESTAMPTZ,
    stops INT NOT NULL DEFAULT 0
);
CREATE INDEX build_journeys_prompted_idx ON build_journeys (prompted_at);
