-- How setting up Google Cloud from Admin stands. What it made is in the settings themselves.
CREATE TABLE google_setup (
    id          BOOLEAN PRIMARY KEY DEFAULT true CHECK (id),
    state       TEXT NOT NULL CHECK (state IN ('running', 'ready', 'failed')),
    step        TEXT,
    error       TEXT,
    updated_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
