-- One unsubscribe token per person, carried by the link and the List-Unsubscribe header of every
-- news-and-offers email. Posting it turns email_promos off without signing in. Random rather than
-- signed, so the worker (which has no JWT secret) can email it too.
CREATE TABLE email_unsubscribe_tokens (
    user_id    UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    token      TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
