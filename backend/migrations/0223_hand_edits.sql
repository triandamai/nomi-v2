CREATE TABLE project_hand_edits (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    version    BIGINT NOT NULL,
    path       TEXT NOT NULL,
    user_id    UUID REFERENCES users(id) ON DELETE SET NULL,
    what       TEXT[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    seen_at    TIMESTAMPTZ
);

CREATE INDEX project_hand_edits_unseen_idx ON project_hand_edits (project_id, path) WHERE seen_at IS NULL;
CREATE INDEX project_hand_edits_recent_idx ON project_hand_edits (project_id, id DESC);
