ALTER TABLE waitlist_campaigns ADD COLUMN opens_nomi BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE waitlist_entries ADD COLUMN invited_at TIMESTAMPTZ;
CREATE INDEX waitlist_entries_invited ON waitlist_entries (invited_at) WHERE invited_at IS NOT NULL;

CREATE FUNCTION nomi_is_invited(p_user UUID) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM web_credentials wc JOIN waitlist_entries w ON lower(w.email) = lower(wc.email)
        WHERE wc.user_id = p_user AND w.invited_at IS NOT NULL
    )
$$;

CREATE FUNCTION nomi_in_launch_group(p_user UUID, p_group TEXT) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT CASE p_group
        WHEN 'staff' THEN nomi_is_staff(p_user)
        WHEN 'playground' THEN nomi_is_staff(p_user) OR EXISTS (SELECT 1 FROM users u WHERE u.id = p_user AND u.is_playground)
        WHEN 'waitlist' THEN nomi_is_staff(p_user) OR EXISTS (SELECT 1 FROM users u WHERE u.id = p_user AND u.is_playground) OR nomi_is_invited(p_user)
        ELSE true
    END
$$;

CREATE OR REPLACE FUNCTION nomi_beta_blocks(p_user UUID) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT (SELECT beta = 'closed' FROM platform_access) AND NOT nomi_in_launch_group(p_user, 'waitlist')
$$;

CREATE OR REPLACE FUNCTION nomi_beta_allows_signup(p_email TEXT) RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT beta = 'open'
        OR split_part(lower(p_email), '@', 2) = ANY (staff_domains)
        OR EXISTS (SELECT 1 FROM waitlist_entries w WHERE lower(w.email) = lower(p_email) AND w.invited_at IS NOT NULL)
    FROM platform_access
$$;

UPDATE plans SET monthly_tokens = 600000 WHERE slug = 'playground' AND monthly_tokens = 300000;
