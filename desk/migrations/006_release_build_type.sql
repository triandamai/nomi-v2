ALTER TABLE releases ADD COLUMN build_type TEXT NOT NULL DEFAULT 'release' CHECK (build_type IN ('release', 'debug'));
