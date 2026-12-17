-- Project SEO & OpenGraph metadata (used by Koda when scaffolding, editable in the SEO menu,
-- injected at publish time for social share previews) and richer live-app analytics/observability.

ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS seo_title TEXT,
    ADD COLUMN IF NOT EXISTS seo_description TEXT,
    ADD COLUMN IF NOT EXISTS og_title TEXT,
    ADD COLUMN IF NOT EXISTS og_description TEXT,
    ADD COLUMN IF NOT EXISTS og_image_url TEXT,
    ADD COLUMN IF NOT EXISTS twitter_card TEXT NOT NULL DEFAULT 'summary_large_image';

ALTER TABLE site_hits
    DROP CONSTRAINT IF EXISTS site_hits_kind_check,
    ADD CONSTRAINT site_hits_kind_check CHECK (kind IN ('visit', 'pageview', 'form', 'perf', 'error', 'event')),
    ADD COLUMN IF NOT EXISTS path TEXT,
    ADD COLUMN IF NOT EXISTS duration_ms INTEGER,
    ADD COLUMN IF NOT EXISTS visitor_id TEXT,
    ADD COLUMN IF NOT EXISTS error_message TEXT;

CREATE INDEX IF NOT EXISTS site_hits_project_kind_at ON site_hits (project_id, kind, at);
