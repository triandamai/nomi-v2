ALTER TABLE projects
    ADD COLUMN build_order TEXT NOT NULL DEFAULT 'relay' CHECK (build_order IN ('relay', 'build_first')),
    ADD COLUMN chat_mode TEXT NOT NULL DEFAULT 'build' CHECK (chat_mode IN ('build', 'plan'));

ALTER TABLE turn_jobs
    ADD COLUMN mode TEXT NOT NULL DEFAULT 'build' CHECK (mode IN ('build', 'plan')),
    ADD COLUMN delivery TEXT NOT NULL DEFAULT 'next' CHECK (delivery IN ('next', 'after')),
    ADD COLUMN origin TEXT NOT NULL DEFAULT 'person' CHECK (origin IN ('person', 'answer', 'self_fix')),
    ADD COLUMN message_id UUID REFERENCES messages(id) ON DELETE SET NULL;
CREATE INDEX turn_jobs_message_idx ON turn_jobs (message_id) WHERE message_id IS NOT NULL;
