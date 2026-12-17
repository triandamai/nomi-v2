CREATE TABLE platform_access (
    singleton     BOOLEAN PRIMARY KEY DEFAULT true CHECK (singleton),
    beta          TEXT NOT NULL DEFAULT 'open' CHECK (beta IN ('open', 'closed')),
    staff_domains TEXT[] NOT NULL DEFAULT '{nomi.build}',
    changed_by    UUID REFERENCES users(id) ON DELETE SET NULL,
    changed_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO platform_access DEFAULT VALUES;

CREATE FUNCTION nomi_is_staff(p_user UUID) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT EXISTS (SELECT 1 FROM users u WHERE u.id = p_user AND u.is_platform_admin)
        OR EXISTS (SELECT 1 FROM user_permissions up WHERE up.user_id = p_user AND up.scope_type = 'admin')
        OR EXISTS (
            SELECT 1 FROM web_credentials wc, platform_access pa
            WHERE wc.user_id = p_user AND split_part(lower(wc.email), '@', 2) = ANY (pa.staff_domains)
        )
$$;

CREATE FUNCTION nomi_beta_blocks(p_user UUID) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT (SELECT beta = 'closed' FROM platform_access) AND NOT nomi_is_staff(p_user)
$$;

CREATE FUNCTION nomi_beta_allows_signup(p_email TEXT) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT beta = 'open' OR split_part(lower(p_email), '@', 2) = ANY (staff_domains) FROM platform_access
$$;

CREATE TABLE waitlist_settings (
    singleton      BOOLEAN PRIMARY KEY DEFAULT true CHECK (singleton),
    status         TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    closed_message TEXT NOT NULL DEFAULT '',
    launch_date    DATE NOT NULL DEFAULT '2027-02-07',
    updated_by     UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO waitlist_settings DEFAULT VALUES;

CREATE TABLE waitlist_entries (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email             TEXT NOT NULL,
    name              TEXT NOT NULL DEFAULT '',
    business_name     TEXT NOT NULL DEFAULT '',
    business_type     TEXT NOT NULL DEFAULT 'other' CHECK (business_type IN ('umkm', 'small_business', 'company', 'freelancer', 'other')),
    building          TEXT NOT NULL DEFAULT '',
    locale            TEXT NOT NULL DEFAULT 'id' CHECK (locale IN ('id', 'en')),
    source            TEXT NOT NULL DEFAULT 'form' CHECK (source IN ('form', 'beta')),
    priority          BOOLEAN NOT NULL DEFAULT false,
    user_id           UUID REFERENCES users(id) ON DELETE SET NULL,
    utm_source        TEXT NOT NULL DEFAULT '',
    utm_medium        TEXT NOT NULL DEFAULT '',
    utm_campaign      TEXT NOT NULL DEFAULT '',
    referrer_host     TEXT NOT NULL DEFAULT '',
    ip_hash           TEXT NOT NULL DEFAULT '',
    status            TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting', 'emailed', 'joined', 'unsubscribed')),
    unsubscribe_token TEXT NOT NULL UNIQUE DEFAULT encode(gen_random_bytes(32), 'hex'),
    joined_user_id    UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_emailed_at   TIMESTAMPTZ
);
CREATE UNIQUE INDEX waitlist_entries_email_idx ON waitlist_entries (lower(email));
CREATE INDEX waitlist_entries_queue_idx ON waitlist_entries (priority DESC, created_at);
CREATE INDEX waitlist_entries_ip_idx ON waitlist_entries (ip_hash, created_at);

CREATE TABLE waitlist_events (
    id            BIGSERIAL PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN ('view', 'manifesto_view', 'cta_click', 'submit', 'submit_error', 'playground_click')),
    path          TEXT NOT NULL DEFAULT '',
    referrer_host TEXT NOT NULL DEFAULT '',
    utm_source    TEXT NOT NULL DEFAULT '',
    utm_medium    TEXT NOT NULL DEFAULT '',
    utm_campaign  TEXT NOT NULL DEFAULT '',
    visitor_id    TEXT NOT NULL DEFAULT '',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX waitlist_events_created_idx ON waitlist_events (created_at);

CREATE TABLE waitlist_campaigns (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    subject     TEXT NOT NULL,
    body        TEXT NOT NULL,
    action_label TEXT NOT NULL DEFAULT '',
    action_url  TEXT NOT NULL DEFAULT '',
    audience    JSONB NOT NULL DEFAULT '{}',
    status      TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'sending', 'sent')),
    wave        INTEGER NOT NULL,
    created_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at     TIMESTAMPTZ
);

CREATE TABLE waitlist_outbox (
    id          BIGSERIAL PRIMARY KEY,
    campaign_id UUID NOT NULL REFERENCES waitlist_campaigns(id) ON DELETE CASCADE,
    entry_id    UUID REFERENCES waitlist_entries(id) ON DELETE CASCADE,
    to_email    TEXT NOT NULL,
    is_test     BOOLEAN NOT NULL DEFAULT false,
    status      TEXT NOT NULL DEFAULT 'queued' CHECK (status IN ('queued', 'sent', 'failed')),
    attempts    INTEGER NOT NULL DEFAULT 0,
    last_error  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at     TIMESTAMPTZ
);
CREATE INDEX waitlist_outbox_queued_idx ON waitlist_outbox (id) WHERE status = 'queued';
