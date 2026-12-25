CREATE TABLE preview_shares (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    token_hash  TEXT NOT NULL UNIQUE,
    created_by  UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ NOT NULL,
    revoked_at  TIMESTAMPTZ,
    closed_by   TEXT CHECK (closed_by IN ('builder', 'reports', 'staff')),
    CHECK ((revoked_at IS NULL) = (closed_by IS NULL))
);
CREATE INDEX preview_shares_project_idx ON preview_shares (project_id, created_at DESC);

CREATE TABLE preview_share_reports (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    share_id    UUID NOT NULL REFERENCES preview_shares(id) ON DELETE CASCADE,
    reason      TEXT NOT NULL CHECK (reason IN ('spam', 'abuse', 'personal_info', 'illegal', 'other')),
    reporter    TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (share_id, reporter)
);
CREATE INDEX preview_share_reports_created_at_idx ON preview_share_reports (created_at DESC);
