ALTER TABLE projects ADD COLUMN builder_agent_session_id UUID REFERENCES agent_sessions(id) ON DELETE SET NULL;
