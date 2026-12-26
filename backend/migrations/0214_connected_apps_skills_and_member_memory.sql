CREATE TABLE app_connections (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id        UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    connection_id  TEXT NOT NULL UNIQUE,
    app            TEXT NOT NULL,
    app_name       TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'active', 'attention')),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX app_connections_user_idx ON app_connections (user_id, app);

CREATE TABLE user_agent_off (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    agent_type  TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('app', 'skill')),
    key         TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, agent_type, kind, key)
);

ALTER TABLE user_agent_skills DROP CONSTRAINT user_agent_skills_origin_check;
ALTER TABLE user_agent_skills
    ADD CONSTRAINT user_agent_skills_origin_check CHECK (origin IN ('typed', 'upload', 'link', 'library', 'nomi'));

ALTER TABLE user_agent_settings
    ADD COLUMN memory TEXT NOT NULL DEFAULT 'all' CHECK (memory IN ('all', 'own', 'none'));

ALTER TABLE erasure_cleanups DROP CONSTRAINT erasure_cleanups_kind_check;
ALTER TABLE erasure_cleanups
    ADD CONSTRAINT erasure_cleanups_kind_check CHECK (kind IN ('blob', 'blob_prefix', 'project_prefix', 'shipyard_app', 'app_connection'));
