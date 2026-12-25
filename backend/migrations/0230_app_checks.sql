CREATE TABLE app_checks (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    turn_job_id UUID REFERENCES turn_jobs(id) ON DELETE CASCADE,
    looked_by   TEXT NOT NULL CHECK (looked_by IN ('browser', 'inspector')),
    problems    TEXT[] NOT NULL,
    sent_back   BOOLEAN NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX app_checks_project_idx ON app_checks (project_id, created_at DESC);
CREATE INDEX app_checks_turn_idx ON app_checks (turn_job_id) WHERE turn_job_id IS NOT NULL;
