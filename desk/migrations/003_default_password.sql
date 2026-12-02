-- Accounts waiting for their first sign-in with the team's default password. Such an account has
-- no password of its own (password_hash '!' matches nothing) and must choose one before using the desk.
ALTER TABLE users ADD COLUMN must_reset BOOLEAN NOT NULL DEFAULT false;
