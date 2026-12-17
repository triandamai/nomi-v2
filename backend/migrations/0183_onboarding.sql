CREATE TABLE user_onboarding (
    user_id              UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    step                 SMALLINT NOT NULL DEFAULT 1 CHECK (step BETWEEN 1 AND 5),
    goal                 TEXT CHECK (goal IN ('business_app', 'website', 'internal_tool', 'brand_material', 'other')),
    code_comfort         TEXT CHECK (code_comfort IN ('never', 'some', 'fluent')),
    heard_from           TEXT CHECK (heard_from IN ('instagram', 'tiktok', 'youtube', 'google', 'ai_assistant', 'friend', 'community', 'x', 'facebook', 'other')),
    heard_from_other     TEXT CHECK (char_length(heard_from_other) <= 120),
    business_description TEXT CHECK (char_length(business_description) <= 1000),
    business_link        TEXT CHECK (char_length(business_link) <= 300),
    signup_utm_source    TEXT CHECK (char_length(signup_utm_source) <= 120),
    signup_utm_medium    TEXT CHECK (char_length(signup_utm_medium) <= 120),
    signup_utm_campaign  TEXT CHECK (char_length(signup_utm_campaign) <= 120),
    signup_utm_term      TEXT CHECK (char_length(signup_utm_term) <= 120),
    signup_utm_content   TEXT CHECK (char_length(signup_utm_content) <= 120),
    signup_referrer_host TEXT CHECK (char_length(signup_referrer_host) <= 120),
    started_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at         TIMESTAMPTZ,
    skipped              BOOLEAN NOT NULL DEFAULT false
);

ALTER TABLE sign_in_challenges ADD COLUMN attribution JSONB;
ALTER TABLE google_sign_in_states ADD COLUMN attribution JSONB;
