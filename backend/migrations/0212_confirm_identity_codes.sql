ALTER TABLE sign_in_challenges DROP CONSTRAINT IF EXISTS sign_in_challenges_purpose_check;
ALTER TABLE sign_in_challenges ADD CONSTRAINT sign_in_challenges_purpose_check
    CHECK (purpose IN ('register', 'login', 'change_email', 'delete_account', 'confirm_identity'));
