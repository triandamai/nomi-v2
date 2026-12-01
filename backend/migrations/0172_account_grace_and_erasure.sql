-- Closing an account can be undone for 30 days: signing in again restores it. After that its
-- content is erased (see nomi-worker's account_erasure), keeping only what the law requires.

-- When the closed account's content was erased; the row itself stays, as the key the kept
-- billing records and anonymised usage point at.
ALTER TABLE users ADD COLUMN erased_at TIMESTAMPTZ;
CREATE INDEX users_awaiting_erasure_idx ON users (deleted_at) WHERE deleted_at IS NOT NULL AND erased_at IS NULL;

-- The account a workspace was closed with (it was the only one in it), so restoring the account
-- reopens it. Cleared when the workspace reopens or the account is erased.
ALTER TABLE organizations ADD COLUMN closed_with_account UUID REFERENCES users(id) ON DELETE SET NULL;
CREATE INDEX organizations_closed_with_account_idx ON organizations (closed_with_account) WHERE closed_with_account IS NOT NULL;

-- A membership that was active when its account closed, made active again on restore.
ALTER TABLE memberships ADD COLUMN removed_with_account BOOLEAN NOT NULL DEFAULT false;

-- What erasing an account still has to remove outside the database once its transaction has
-- committed: stored files (one key, or everything under a prefix), a project's files, a
-- published app. A failure keeps the row, with the attempt counted and the next try pushed back.
CREATE TABLE erasure_cleanups (
    id         BIGSERIAL PRIMARY KEY,
    kind       TEXT NOT NULL CHECK (kind IN ('blob', 'blob_prefix', 'project_prefix', 'shipyard_app')),
    target     TEXT NOT NULL,
    -- The Shipyard organisation of a 'shipyard_app'.
    org_key    TEXT,
    attempts   INT NOT NULL DEFAULT 0,
    retry_at   TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX erasure_cleanups_due_idx ON erasure_cleanups (retry_at);
