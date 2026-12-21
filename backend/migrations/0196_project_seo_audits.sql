-- Project SEO audits: stored audit runs (4 Lighthouse-style scores + 34 checks) and autopilot settings.

CREATE TABLE IF NOT EXISTS project_seo_audits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    audit_type TEXT NOT NULL DEFAULT 'quick' CHECK (audit_type IN ('quick', 'standard', 'comprehensive')),
    code_version INTEGER NOT NULL DEFAULT 1,
    published_version INTEGER,
    performance_score SMALLINT,
    accessibility_score SMALLINT,
    best_practices_score SMALLINT,
    seo_score SMALLINT,
    checks_total SMALLINT NOT NULL DEFAULT 34,
    checks_passed SMALLINT NOT NULL DEFAULT 0,
    checks_warned SMALLINT NOT NULL DEFAULT 0,
    checks_failed SMALLINT NOT NULL DEFAULT 0,
    changes_summary TEXT NOT NULL DEFAULT 'Initial audit',
    checks JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS project_seo_audits_project_created
    ON project_seo_audits (project_id, created_at DESC);

CREATE TABLE IF NOT EXISTS project_seo_autopilot (
    project_id UUID PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    quick_audit_enabled BOOLEAN NOT NULL DEFAULT true,
    standard_audit_enabled BOOLEAN NOT NULL DEFAULT false,
    comprehensive_audit_enabled BOOLEAN NOT NULL DEFAULT false,
    auto_fix_mode TEXT NOT NULL DEFAULT 'off' CHECK (auto_fix_mode IN ('off', 'critical_high', 'all')),
    auto_publish_fixes BOOLEAN NOT NULL DEFAULT false,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
