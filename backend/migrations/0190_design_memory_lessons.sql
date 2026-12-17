CREATE TABLE design_memory_lessons (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    scope              TEXT NOT NULL CHECK (scope IN ('user', 'workspace', 'global_craft')),
    user_id            UUID REFERENCES users(id) ON DELETE CASCADE,
    vertical           TEXT NOT NULL DEFAULT 'general',
    modality           TEXT NOT NULL DEFAULT 'design' CHECK (modality IN ('design', 'deck', 'video', 'asset')),
    lesson_kind        TEXT NOT NULL CHECK (lesson_kind IN ('self_fix', 'direction_win', 'feedback_resolved', 'visual_qa_fix')),
    summary            TEXT NOT NULL CHECK (char_length(summary) > 0 AND char_length(summary) <= 280),
    evidence           JSONB NOT NULL DEFAULT '{}'::jsonb,
    embedding          VECTOR(1536),
    embedding_provider TEXT NOT NULL DEFAULT '',
    embedding_model    TEXT NOT NULL DEFAULT '',
    weight             DOUBLE PRECISION NOT NULL DEFAULT 1.0 CHECK (weight >= 0.1 AND weight <= 5.0),
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_used_at       TIMESTAMPTZ,
    archived_at        TIMESTAMPTZ,
    CONSTRAINT design_memory_lessons_scope_user_check CHECK (
        (scope = 'global_craft' AND user_id IS NULL)
        OR (scope IN ('user', 'workspace') AND user_id IS NOT NULL)
    )
);

CREATE INDEX design_memory_lessons_scope_user_idx
    ON design_memory_lessons (scope, user_id, vertical, lesson_kind)
    WHERE archived_at IS NULL;

CREATE INDEX design_memory_lessons_unembedded_idx
    ON design_memory_lessons (created_at)
    WHERE embedding IS NULL AND archived_at IS NULL;

CREATE INDEX design_memory_lessons_embedding_idx
    ON design_memory_lessons USING ivfflat (embedding vector_cosine_ops) WITH (lists = 100);
