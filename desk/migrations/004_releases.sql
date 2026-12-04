CREATE TABLE branch_events (
    id          SERIAL PRIMARY KEY,
    branch      TEXT NOT NULL,
    source      TEXT NOT NULL,
    commit_sha  TEXT NOT NULL,
    created_by  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE releases (
    id            SERIAL PRIMARY KEY,
    environment   TEXT NOT NULL CHECK (environment IN ('staging', 'production')),
    branch        TEXT NOT NULL,
    version       TEXT NOT NULL,
    tag           TEXT NOT NULL UNIQUE,
    commit_sha    TEXT NOT NULL,
    previous_tag  TEXT,
    notes         TEXT NOT NULL DEFAULT '',
    status        TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'failed')),
    failure       TEXT,
    created_by    INTEGER NOT NULL REFERENCES users(id),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    published_by  INTEGER REFERENCES users(id),
    published_at  TIMESTAMPTZ,
    run_id        BIGINT,
    run_status    TEXT,
    run_conclusion TEXT
);
CREATE INDEX releases_branch_idx ON releases (branch);

CREATE TABLE release_approvals (
    release_id  INTEGER NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    user_id     INTEGER NOT NULL REFERENCES users(id),
    commit_sha  TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (release_id, user_id)
);
