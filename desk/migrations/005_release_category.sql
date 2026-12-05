ALTER TABLE releases ADD COLUMN category TEXT NOT NULL DEFAULT 'platform' CHECK (category IN ('platform', 'native'));
