CREATE TABLE chat_leases (
    session_id UUID PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
    holder UUID NOT NULL,
    until TIMESTAMPTZ NOT NULL
);
