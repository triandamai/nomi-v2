ALTER TABLE waitlist_entries
    ADD COLUMN referral_code TEXT,
    ADD COLUMN referred_by_id UUID REFERENCES waitlist_entries(id) ON DELETE SET NULL,
    ADD COLUMN referral_display_name TEXT NOT NULL DEFAULT '',
    ADD COLUMN referral_disqualified BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN referral_disqualified_reason TEXT NOT NULL DEFAULT '',
    ADD COLUMN referral_disqualified_at TIMESTAMPTZ,
    ADD COLUMN referral_reward_tokens BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN referral_reward_granted_at TIMESTAMPTZ;

UPDATE waitlist_entries
SET referral_code = translate(upper(substr(md5(gen_random_uuid()::text), 1, 8)), '01OI', '2345')
WHERE referral_code IS NULL;

ALTER TABLE waitlist_entries
    ALTER COLUMN referral_code SET DEFAULT translate(upper(substr(md5(gen_random_uuid()::text), 1, 8)), '01OI', '2345'),
    ALTER COLUMN referral_code SET NOT NULL;

CREATE UNIQUE INDEX waitlist_entries_referral_code_idx ON waitlist_entries (upper(referral_code));
CREATE INDEX waitlist_entries_referred_by_idx ON waitlist_entries (referred_by_id) WHERE verified_at IS NOT NULL;

ALTER TABLE waitlist_campaigns
    ADD COLUMN sender TEXT NOT NULL DEFAULT 'nomi' CHECK (sender IN ('nomi', 'ceo'));
