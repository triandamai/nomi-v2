ALTER TABLE waitlist_entries
    DROP CONSTRAINT waitlist_entries_status_check,
    ADD CONSTRAINT waitlist_entries_status_check
        CHECK (status IN ('pending', 'waiting', 'emailed', 'joined', 'unsubscribed')),
    ADD COLUMN verify_token TEXT UNIQUE DEFAULT encode(gen_random_bytes(32), 'hex'),
    ADD COLUMN verified_at TIMESTAMPTZ;

UPDATE waitlist_entries
SET verify_token = encode(gen_random_bytes(32), 'hex')
WHERE verify_token IS NULL;

UPDATE waitlist_entries
SET verified_at = created_at
WHERE verified_at IS NULL;

ALTER TABLE waitlist_entries
    ALTER COLUMN verify_token SET NOT NULL;
