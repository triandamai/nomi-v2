ALTER TABLE help_threads ADD COLUMN project_id UUID REFERENCES projects(id) ON DELETE SET NULL;
