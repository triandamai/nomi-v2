CREATE TABLE IF NOT EXISTS project_preview_comments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    parent_id UUID REFERENCES project_preview_comments(id) ON DELETE CASCADE,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    route_path TEXT NOT NULL DEFAULT '/' CHECK (char_length(route_path) BETWEEN 1 AND 512),
    selector TEXT,
    design_id TEXT,
    x_pct REAL NOT NULL DEFAULT 0.5 CHECK (x_pct >= 0.0 AND x_pct <= 1.0),
    y_pct REAL NOT NULL DEFAULT 0.5 CHECK (y_pct >= 0.0 AND y_pct <= 1.0),
    body TEXT NOT NULL CHECK (char_length(body) BETWEEN 1 AND 2000),
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved')),
    resolved_by UUID REFERENCES users(id) ON DELETE SET NULL,
    resolved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS project_preview_comments_project_idx
    ON project_preview_comments (project_id, created_at ASC);
