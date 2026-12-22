-- Project branding settings: browser tab icon (favicon), default app appearance/accent,
-- and "Built with Nomi" published-app badge visibility.

ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS favicon_url TEXT,
    ADD COLUMN IF NOT EXISTS branding_theme TEXT NOT NULL DEFAULT 'system',
    ADD COLUMN IF NOT EXISTS branding_accent TEXT,
    ADD COLUMN IF NOT EXISTS show_nomi_badge BOOLEAN NOT NULL DEFAULT TRUE;
