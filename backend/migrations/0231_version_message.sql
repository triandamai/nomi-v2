ALTER TABLE project_versions ADD COLUMN reply_id UUID;
ALTER TABLE project_versions ADD COLUMN message_id UUID REFERENCES messages(id) ON DELETE SET NULL;

CREATE INDEX project_versions_message_idx ON project_versions (message_id) WHERE message_id IS NOT NULL;
