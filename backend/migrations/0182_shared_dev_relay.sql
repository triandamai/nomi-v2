-- The single shared development Relay stack on Shipyard: one Postgres, PostgREST, Relay and
-- functions runtime shared across all projects in dev mode (each project gets its own schema and
-- roles inside it, routed by path /p/<slug>). Production backends remain dedicated per project in
-- project_relays.
CREATE TABLE shared_dev_relay (
    id            BOOLEAN PRIMARY KEY DEFAULT true CHECK (id),
    shipyard_org  TEXT NOT NULL,
    shipyard_app  TEXT NOT NULL,
    url           TEXT,
    control_key   BYTEA NOT NULL,
    version       TEXT NOT NULL,
    state         TEXT NOT NULL CHECK (state IN ('creating', 'ready', 'failed')),
    step          TEXT,
    error         TEXT,
    secrets_made  BOOLEAN NOT NULL DEFAULT false,
    updated_by    UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
