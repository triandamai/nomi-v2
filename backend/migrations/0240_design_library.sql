CREATE TABLE design_library (
    only_row BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (only_row),
    designs JSONB NOT NULL DEFAULT '[]',
    etag TEXT,
    kept_at TIMESTAMPTZ,
    next_look_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO design_library DEFAULT VALUES;

CREATE TABLE project_designs (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    place INTEGER NOT NULL,
    design_id TEXT NOT NULL,
    lesson TEXT NOT NULL,
    is_base BOOLEAN NOT NULL DEFAULT FALSE,
    given_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, place)
);
