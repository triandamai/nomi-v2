-- What each person accepted of Nomi's legal documents, and when: evidence of consent under UU PDP.
-- Append-only, and deliberately without a foreign key to users, so erasing an account never
-- erases the record of what it agreed to.
CREATE TABLE legal_acceptances (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL,
    document    TEXT NOT NULL,
    version     TEXT NOT NULL,
    channel     TEXT NOT NULL,
    ip_hash     TEXT,
    accepted_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX legal_acceptances_user ON legal_acceptances (user_id, document, accepted_at DESC);

-- News and offers become opt-in for new accounts. Existing accounts keep what they had in effect:
-- those without a preferences row were treated as opted in, so they get a row saying so.
INSERT INTO user_preferences (user_id, email_promos)
SELECT u.id, true FROM users u
WHERE NOT EXISTS (SELECT 1 FROM user_preferences p WHERE p.user_id = u.id);
ALTER TABLE user_preferences ALTER COLUMN email_promos SET DEFAULT false;
