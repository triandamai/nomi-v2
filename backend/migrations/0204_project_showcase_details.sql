-- Rich Showcase settings: remixable toggle, custom display name, subtitle, category, description, and up to 6 preview screenshots.

ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS showcase_remixable BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN IF NOT EXISTS showcase_name TEXT,
    ADD COLUMN IF NOT EXISTS showcase_subtitle TEXT,
    ADD COLUMN IF NOT EXISTS showcase_category TEXT NOT NULL DEFAULT 'Other',
    ADD COLUMN IF NOT EXISTS showcase_description TEXT,
    ADD COLUMN IF NOT EXISTS showcase_screenshots JSONB NOT NULL DEFAULT '[]'::jsonb;
