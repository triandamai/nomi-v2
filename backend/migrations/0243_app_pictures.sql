ALTER TABLE plans ADD COLUMN monthly_pictures INTEGER NOT NULL DEFAULT 10 CHECK (monthly_pictures >= 0);
UPDATE plans SET monthly_pictures = 100 WHERE slug = 'pro';
UPDATE plans SET monthly_pictures = 0 WHERE slug = 'playground';

ALTER TABLE llm_usage ADD COLUMN pictures INTEGER NOT NULL DEFAULT 0 CHECK (pictures >= 0);

CREATE TABLE app_pictures (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    batch_id UUID NOT NULL,
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    session_id UUID REFERENCES sessions(id) ON DELETE SET NULL,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    paid_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    prompt TEXT NOT NULL,
    alt TEXT NOT NULL,
    shape TEXT NOT NULL,
    large BOOLEAN NOT NULL DEFAULT false,
    source_path TEXT,
    by_hand BOOLEAN NOT NULL DEFAULT false,
    state TEXT NOT NULL DEFAULT 'waiting' CHECK (state IN ('waiting', 'making', 'made', 'failed')),
    tries INTEGER NOT NULL DEFAULT 0,
    why TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    started_at TIMESTAMPTZ,
    done_at TIMESTAMPTZ
);

CREATE INDEX app_pictures_due ON app_pictures (created_at) WHERE state IN ('waiting', 'making');
CREATE INDEX app_pictures_of_a_project ON app_pictures (project_id, path);
CREATE INDEX app_pictures_promised ON app_pictures (paid_by) WHERE state IN ('waiting', 'making');
