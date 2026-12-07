CREATE TABLE projects (
    id                 SERIAL PRIMARY KEY,
    key                TEXT NOT NULL UNIQUE,
    name               TEXT NOT NULL,
    description        TEXT NOT NULL DEFAULT '',
    icon               TEXT NOT NULL DEFAULT 'folder-kanban',
    color              TEXT NOT NULL DEFAULT 'mint',
    status             TEXT NOT NULL DEFAULT 'in_progress' CHECK (status IN ('planning', 'in_progress', 'at_risk', 'on_hold', 'completed')),
    lead_id            INTEGER REFERENCES members(id) ON DELETE SET NULL,
    start_date         DATE,
    due_date           DATE,
    next_issue_number  INTEGER NOT NULL DEFAULT 1,
    is_private         BOOLEAN NOT NULL DEFAULT false,
    favorited_by       INTEGER[] NOT NULL DEFAULT '{}',
    archived           BOOLEAN NOT NULL DEFAULT false,
    position           INTEGER NOT NULL DEFAULT 0,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE project_members (
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    member_id   INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    role        TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('lead', 'member')),
    PRIMARY KEY (project_id, member_id)
);

CREATE TABLE project_milestones (
    id          SERIAL PRIMARY KEY,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    due_date    DATE NOT NULL,
    status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'done')),
    position    INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX project_milestones_project_idx ON project_milestones (project_id, due_date);

CREATE TABLE project_sprints (
    id          SERIAL PRIMARY KEY,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    goal        TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned', 'active', 'completed')),
    start_date  DATE,
    end_date    DATE,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX project_sprints_project_idx ON project_sprints (project_id, position);

CREATE TABLE issues (
    id             SERIAL PRIMARY KEY,
    project_id     INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    number         INTEGER NOT NULL,
    key            TEXT NOT NULL UNIQUE,
    type           TEXT NOT NULL DEFAULT 'task' CHECK (type IN ('epic', 'task', 'bug', 'subtask')),
    parent_id      INTEGER REFERENCES issues(id) ON DELETE SET NULL,
    sprint_id      INTEGER REFERENCES project_sprints(id) ON DELETE SET NULL,
    title          TEXT NOT NULL,
    description    TEXT NOT NULL DEFAULT '',
    status         TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('idea', 'todo', 'in_progress', 'review', 'blocked', 'done')),
    priority       TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('urgent', 'high', 'medium', 'low', 'none')),
    assignee_id    INTEGER REFERENCES members(id) ON DELETE SET NULL,
    reporter_id    INTEGER REFERENCES members(id) ON DELETE SET NULL,
    start_date     DATE,
    due_date       DATE,
    estimate       TEXT NOT NULL DEFAULT '',
    recur          TEXT NOT NULL DEFAULT '',
    labels         TEXT[] NOT NULL DEFAULT '{}',
    github_branch  TEXT NOT NULL DEFAULT '',
    github_pr_url  TEXT NOT NULL DEFAULT '',
    wiki_slug      TEXT NOT NULL DEFAULT '',
    release_tag    TEXT NOT NULL DEFAULT '',
    favorited_by   INTEGER[] NOT NULL DEFAULT '{}',
    archived       BOOLEAN NOT NULL DEFAULT false,
    position       INTEGER NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at   TIMESTAMPTZ,
    UNIQUE (project_id, number)
);
CREATE INDEX issues_project_status_idx ON issues (project_id, status, position);
CREATE INDEX issues_parent_idx ON issues (parent_id);
CREATE INDEX issues_assignee_idx ON issues (assignee_id);
CREATE INDEX issues_sprint_idx ON issues (sprint_id);

CREATE TABLE issue_dependencies (
    issue_id       INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    blocked_by_id  INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    PRIMARY KEY (issue_id, blocked_by_id),
    CHECK (issue_id <> blocked_by_id)
);

CREATE TABLE issue_comments (
    id          SERIAL PRIMARY KEY,
    issue_id    INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id   INTEGER REFERENCES members(id) ON DELETE SET NULL,
    body        TEXT NOT NULL,
    reactions   JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX issue_comments_issue_idx ON issue_comments (issue_id, created_at);

CREATE TABLE user_google_connections (
    user_id               INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    google_email          TEXT NOT NULL,
    access_token_enc      TEXT NOT NULL,
    refresh_token_enc     TEXT NOT NULL,
    expires_at            TIMESTAMPTZ NOT NULL,
    scope                 TEXT NOT NULL DEFAULT '',
    drive_root_folder_id  TEXT,
    connected_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE project_files (
    id                  SERIAL PRIMARY KEY,
    project_id          INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    issue_id            INTEGER REFERENCES issues(id) ON DELETE SET NULL,
    title               TEXT NOT NULL,
    url                 TEXT NOT NULL,
    mime_type           TEXT NOT NULL DEFAULT '',
    file_kind           TEXT NOT NULL DEFAULT 'link' CHECK (file_kind IN ('gdoc', 'gsheet', 'gslide', 'gfolder', 'pdf', 'image', 'figma', 'github', 'wiki', 'file', 'link')),
    size_bytes          BIGINT,
    drive_file_id       TEXT,
    drive_owner_user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
    managed_by_portal   BOOLEAN NOT NULL DEFAULT false,
    added_by            INTEGER REFERENCES members(id) ON DELETE SET NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX project_files_project_idx ON project_files (project_id, created_at DESC);
CREATE INDEX project_files_issue_idx ON project_files (issue_id);

CREATE TABLE saved_views (
    id          SERIAL PRIMARY KEY,
    project_id  INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    view_type   TEXT NOT NULL DEFAULT 'list' CHECK (view_type IN ('board', 'list', 'table', 'timeline', 'calendar')),
    filters     JSONB NOT NULL DEFAULT '{}'::jsonb,
    group_by    TEXT NOT NULL DEFAULT 'status',
    sort_by     TEXT NOT NULL DEFAULT 'manual',
    created_by  INTEGER REFERENCES members(id) ON DELETE SET NULL,
    is_shared   BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE notifications (
    id            BIGSERIAL PRIMARY KEY,
    recipient_id  INTEGER NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    actor_id      INTEGER REFERENCES members(id) ON DELETE SET NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('mention', 'assign', 'comment', 'status', 'release')),
    issue_id      INTEGER REFERENCES issues(id) ON DELETE CASCADE,
    title         TEXT NOT NULL,
    body          TEXT NOT NULL DEFAULT '',
    href          TEXT NOT NULL DEFAULT '',
    read_at       TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX notifications_recipient_idx ON notifications (recipient_id, read_at, created_at DESC);
