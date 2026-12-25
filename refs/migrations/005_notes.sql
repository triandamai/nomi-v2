ALTER TABLE refs
    ADD COLUMN uses TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN readable TEXT NOT NULL DEFAULT '' CHECK (readable IN ('', 'yes', 'partly', 'no')),
    ADD COLUMN note TEXT NOT NULL DEFAULT '',
    ADD COLUMN note_edited_at TIMESTAMPTZ;
CREATE INDEX refs_uses_idx ON refs USING gin (uses);
