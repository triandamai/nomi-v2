-- How each kind of notification reaches a person: push, email and the in-app inbox (web), per
-- type (nomi_server::notification_settings::Category). Rows are sparse: a NULL channel follows the
-- type's default, or the old all-or-nothing `user_preferences.email_account` switch for email.
CREATE TABLE notification_settings (
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category   TEXT NOT NULL,
    push       BOOLEAN,
    email      BOOLEAN,
    web        BOOLEAN,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, category)
);

-- Which type each inbox row is, so the inbox can say and filter it.
ALTER TABLE notifications ADD COLUMN category TEXT;
