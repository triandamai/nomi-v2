-- What happened to each project's sandbox: every change of state and every failed attempt, with
-- the reason. project_sandboxes keeps only the latest reason. The trigger writes it, so no code
-- path can forget to. Kept for 30 days (nomi-worker retention_worker). Admin → Observability reads it.
CREATE TABLE sandbox_events (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    provider   TEXT NOT NULL,
    sandbox_id TEXT,
    from_state TEXT NOT NULL,
    state      TEXT NOT NULL,
    attempts   INT NOT NULL,
    error      TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX sandbox_events_project_idx ON sandbox_events (project_id);
CREATE INDEX sandbox_events_age_idx ON sandbox_events (created_at);

CREATE FUNCTION track_sandbox_event() RETURNS trigger AS $$
BEGIN
    INSERT INTO sandbox_events (project_id, provider, sandbox_id, from_state, state, attempts, error)
    VALUES (NEW.project_id, NEW.provider, COALESCE(NEW.sandbox_id, OLD.sandbox_id), OLD.state, NEW.state, NEW.attempts, NEW.last_error);
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER project_sandboxes_track_event
    AFTER UPDATE OF state, attempts, last_error ON project_sandboxes
    FOR EACH ROW
    WHEN (OLD.state IS DISTINCT FROM NEW.state OR NEW.attempts > OLD.attempts
          OR (NEW.last_error IS NOT NULL AND OLD.last_error IS DISTINCT FROM NEW.last_error))
    EXECUTE FUNCTION track_sandbox_event();

-- The other logs are read newest first across every project.
CREATE INDEX turn_jobs_created_idx ON turn_jobs (created_at DESC);
CREATE INDEX project_runs_created_idx ON project_runs (created_at DESC);
CREATE INDEX project_publishes_created_idx ON project_publishes (created_at DESC);
CREATE INDEX agent_delegations_created_idx ON agent_delegations (created_at DESC);

-- A JSON list of log lines as one text; null when there are none.
CREATE FUNCTION log_lines(lines JSONB) RETURNS text LANGUAGE sql IMMUTABLE AS $$
    SELECT string_agg(l.value, E'\n' ORDER BY l.ordinality)
    FROM jsonb_array_elements_text(CASE WHEN jsonb_typeof(lines) = 'array' THEN lines ELSE '[]'::jsonb END) WITH ORDINALITY l
$$;

-- Why a turn went badly although it ended normally (nomi-agent-core turn_problems). turn_job_id is
-- a turn_jobs or an agent_delegations id; null when carrying on after an approval. Kept for 30 days.
CREATE TABLE turn_problems (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id  UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    turn_job_id UUID,
    agent_type  TEXT NOT NULL,
    model       TEXT,
    kind        TEXT NOT NULL CHECK (kind IN ('no_answer', 'cut_off', 'hand_off', 'retried')),
    detail      TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX turn_problems_turn_idx ON turn_problems (turn_job_id);
CREATE INDEX turn_problems_session_idx ON turn_problems (session_id);
CREATE INDEX turn_problems_age_idx ON turn_problems (created_at);
CREATE INDEX approval_resumes_created_idx ON approval_resumes (created_at DESC);
