ALTER TABLE waitlist_settings
    ADD COLUMN IF NOT EXISTS hero_asset_url TEXT NOT NULL DEFAULT '';
