CREATE TABLE people (
    id             SERIAL PRIMARY KEY,
    email          TEXT NOT NULL UNIQUE,
    name           TEXT NOT NULL,
    password_hash  TEXT NOT NULL,
    role           TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin', 'member')),
    disabled       BOOLEAN NOT NULL DEFAULT false,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE sessions (
    token_hash  TEXT PRIMARY KEY,
    person_id   INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sessions_person_idx ON sessions (person_id);

CREATE TABLE invites (
    token_hash  TEXT PRIMARY KEY,
    email       TEXT NOT NULL,
    created_by  INTEGER REFERENCES people(id) ON DELETE SET NULL,
    expires_at  TIMESTAMPTZ NOT NULL,
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE refs (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL,
    maker           TEXT NOT NULL DEFAULT '',
    source_url      TEXT,
    found_in        TEXT[] NOT NULL DEFAULT '{}',
    kind            TEXT NOT NULL,
    styles          TEXT[] NOT NULL CHECK (cardinality(styles) > 0),
    topics          TEXT[] NOT NULL DEFAULT '{}',
    moves           TEXT[] NOT NULL DEFAULT '{}',
    subject         TEXT NOT NULL,
    character       TEXT NOT NULL,
    take            TEXT NOT NULL DEFAULT '',
    skip            TEXT NOT NULL DEFAULT '',
    palette         TEXT[] NOT NULL DEFAULT '{}',
    picture_width   INTEGER,
    picture_height  INTEGER,
    picture_tag     TEXT,
    state           TEXT NOT NULL DEFAULT 'live' CHECK (state IN ('waiting', 'live', 'hidden')),
    checked_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    edited_at       TIMESTAMPTZ,
    edited_by       INTEGER REFERENCES people(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (num_nulls(picture_width, picture_height, picture_tag) IN (0, 3))
);
CREATE INDEX refs_kind_idx ON refs (state, kind);
CREATE INDEX refs_styles_idx ON refs USING gin (styles);
CREATE INDEX refs_topics_idx ON refs USING gin (topics);
CREATE INDEX refs_moves_idx ON refs USING gin (moves);
