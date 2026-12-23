ALTER TABLE agent_keys ADD COLUMN can_add BOOLEAN NOT NULL DEFAULT false;

ALTER TABLE refs
    ADD COLUMN saved_with    INTEGER REFERENCES agent_keys(id) ON DELETE SET NULL,
    ADD COLUMN upload_hash   TEXT UNIQUE,
    ADD COLUMN upload_until  TIMESTAMPTZ;
CREATE INDEX refs_picture_tag_idx ON refs (picture_tag);
