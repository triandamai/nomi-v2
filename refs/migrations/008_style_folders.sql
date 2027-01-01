ALTER TABLE refs
    ADD COLUMN folder TEXT NOT NULL DEFAULT '',
    ADD COLUMN folder_edited_at TIMESTAMPTZ;
CREATE INDEX refs_folder_idx ON refs (state, folder);
