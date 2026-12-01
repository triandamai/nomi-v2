-- Nomi Desk: the team's content and go-to-market workspace.

-- The team roster. A member may exist before they have an account (rotation, owners).
CREATE TABLE members (
    id          SERIAL PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    email       TEXT UNIQUE,
    is_founder  BOOLEAN NOT NULL DEFAULT false,
    active      BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Accounts that can sign in. Only addresses on the team domain are ever created.
CREATE TABLE users (
    id             SERIAL PRIMARY KEY,
    email          TEXT NOT NULL UNIQUE,
    name           TEXT NOT NULL,
    password_hash  TEXT NOT NULL,
    role           TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin', 'member')),
    member_id      INTEGER UNIQUE REFERENCES members(id) ON DELETE SET NULL,
    disabled       BOOLEAN NOT NULL DEFAULT false,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_login_at  TIMESTAMPTZ
);

-- Sessions and invites keep only a hash of their token.
CREATE TABLE sessions (
    token_hash  TEXT PRIMARY KEY,
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sessions_user_idx ON sessions (user_id);

CREATE TABLE invites (
    token_hash  TEXT PRIMARY KEY,
    email       TEXT NOT NULL,
    member_id   INTEGER REFERENCES members(id) ON DELETE SET NULL,
    role        TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin', 'member')),
    created_by  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    expires_at  TIMESTAMPTZ NOT NULL,
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One row: rotation, slots, targets.
CREATE TABLE settings (
    id     INTEGER PRIMARY KEY CHECK (id = 1),
    value  JSONB NOT NULL
);

CREATE TABLE ideas (
    id          SERIAL PRIMARY KEY,
    text        TEXT NOT NULL,
    refs        TEXT[] NOT NULL DEFAULT '{}',
    pillar      TEXT NOT NULL DEFAULT '',
    platform    TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'planned', 'archived')),
    votes       INTEGER[] NOT NULL DEFAULT '{}',
    author_id   INTEGER REFERENCES members(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE posts (
    id          SERIAL PRIMARY KEY,
    title       TEXT NOT NULL,
    account     TEXT NOT NULL CHECK (account IN ('nomi', 'personal')),
    owner_id    INTEGER REFERENCES members(id) ON DELETE SET NULL,
    platform    TEXT NOT NULL,
    format      TEXT NOT NULL DEFAULT '',
    pillar      TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'scheduled' CHECK (status IN ('draft', 'scheduled', 'posted')),
    date        DATE,
    time        TEXT NOT NULL DEFAULT '',
    drive_url   TEXT NOT NULL DEFAULT '',
    post_url    TEXT NOT NULL DEFAULT '',
    caption     TEXT NOT NULL DEFAULT '',
    refs        TEXT[] NOT NULL DEFAULT '{}',
    stats       JSONB,
    stats_at    TIMESTAMPTZ,
    idea_id     INTEGER REFERENCES ideas(id) ON DELETE SET NULL,
    -- Set on @nomibuild rotation slots: at most one generated post per day.
    slot_date   DATE UNIQUE,
    created_by  INTEGER REFERENCES members(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX posts_date_idx ON posts (date);

CREATE TABLE dm_logs (
    member_id  INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    date       DATE NOT NULL,
    count      INTEGER NOT NULL DEFAULT 0 CHECK (count >= 0 AND count <= 1000),
    PRIMARY KEY (member_id, date)
);

CREATE TABLE items (
    id        SERIAL PRIMARY KEY,
    title     TEXT NOT NULL,
    area      TEXT NOT NULL CHECK (area IN ('launch', 'content', 'tools', 'ops')),
    owner     TEXT NOT NULL DEFAULT 'Unassigned',
    status    TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'doing', 'blocked', 'done')),
    due       DATE,
    notes     TEXT NOT NULL DEFAULT '',
    source    INTEGER,
    position  INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE budget_lines (
    id        SERIAL PRIMARY KEY,
    item      TEXT NOT NULL,
    for_who   TEXT NOT NULL DEFAULT '',
    qty       NUMERIC NOT NULL DEFAULT 1,
    unit      NUMERIC NOT NULL DEFAULT 0,
    currency  TEXT NOT NULL DEFAULT 'IDR' CHECK (currency IN ('IDR', 'USD')),
    period    TEXT NOT NULL DEFAULT 'once' CHECK (period IN ('month', 'year', 'once')),
    paid_by   TEXT NOT NULL DEFAULT '',
    status    TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned', 'bought', 'reimbursed')),
    notes     TEXT NOT NULL DEFAULT '',
    position  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE channels (
    id        SERIAL PRIMARY KEY,
    account   TEXT NOT NULL CHECK (account IN ('nomi', 'personal')),
    platform  TEXT NOT NULL,
    focus     TEXT[] NOT NULL DEFAULT '{}',
    actions   TEXT[] NOT NULL DEFAULT '{}',
    best      TEXT NOT NULL DEFAULT '',
    notes     TEXT NOT NULL DEFAULT '',
    position  INTEGER NOT NULL DEFAULT 0
);

-- What changed, by whom: the team's shared feed.
CREATE TABLE activity (
    id        BIGSERIAL PRIMARY KEY,
    actor_id  INTEGER REFERENCES members(id) ON DELETE SET NULL,
    summary   TEXT NOT NULL,
    href      TEXT,
    at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX activity_at_idx ON activity (at DESC);
