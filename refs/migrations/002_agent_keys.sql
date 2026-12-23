CREATE TABLE agent_keys (
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    key_hash      TEXT NOT NULL UNIQUE,
    key_start     TEXT NOT NULL,
    created_by    INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    uses          BIGINT NOT NULL DEFAULT 0,
    last_used_at  TIMESTAMPTZ,
    revoked_at    TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX agent_keys_person_idx ON agent_keys (created_by);
