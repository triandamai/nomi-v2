ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS slug TEXT,
    ADD COLUMN IF NOT EXISTS analytics_mode TEXT NOT NULL DEFAULT 'on' CHECK (analytics_mode IN ('on', 'gdpr', 'off')),
    ADD COLUMN IF NOT EXISTS notification_prefs JSONB NOT NULL DEFAULT '{"deploy_alerts":true,"crew_questions":true,"seo_audit_alerts":false}'::jsonb;

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_org_slug
    ON projects (org_id, slug)
    WHERE slug IS NOT NULL AND slug <> '';
