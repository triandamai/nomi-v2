ALTER TABLE user_onboarding ADD COLUMN asked_later_at TIMESTAMPTZ;

UPDATE user_onboarding SET asked_later_at = completed_at WHERE completed_at IS NOT NULL;
