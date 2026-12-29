-- A publish that started but has no project_publishes row yet: its backend is being woken and its
-- database updated, which can take minutes. seen_at is refreshed while the work goes on, so one
-- that a restart cut off is noticed and recorded as a failed publish.
CREATE TABLE publish_preparations (
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    environment TEXT NOT NULL,
    id          UUID NOT NULL DEFAULT gen_random_uuid(),
    created_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    started_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    seen_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, environment)
);
