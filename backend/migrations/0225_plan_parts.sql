ALTER TABLE agent_plans
    ADD COLUMN parts JSONB,
    ADD COLUMN build_job_id UUID REFERENCES turn_jobs(id) ON DELETE SET NULL;
CREATE INDEX agent_plans_parts_idx ON agent_plans (session_id, created_at DESC) WHERE parts IS NOT NULL;
CREATE INDEX agent_plans_build_job_idx ON agent_plans (build_job_id) WHERE build_job_id IS NOT NULL;
