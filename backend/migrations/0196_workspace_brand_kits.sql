CREATE TABLE IF NOT EXISTS workspace_brand_kits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    is_default BOOLEAN NOT NULL DEFAULT false,
    logo_url TEXT,
    palette JSONB NOT NULL DEFAULT '{}'::jsonb,
    typography JSONB NOT NULL DEFAULT '{}'::jsonb,
    radii_px INTEGER CHECK (radii_px IS NULL OR radii_px BETWEEN 0 AND 48),
    tone_notes TEXT NOT NULL DEFAULT '',
    dos_and_donts TEXT NOT NULL DEFAULT '',
    source_url TEXT,
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS workspace_brand_kits_org_default_idx
    ON workspace_brand_kits (org_id) WHERE is_default = true;

CREATE INDEX IF NOT EXISTS workspace_brand_kits_org_idx
    ON workspace_brand_kits (org_id, created_at DESC);
