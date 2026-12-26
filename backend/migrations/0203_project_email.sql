-- Project Email: verified sender identities (addresses & domains), sent email history, and org suppressions.

CREATE TABLE IF NOT EXISTS project_email_identities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('address', 'domain')),
    value TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'verified', 'failed')),
    verification_token TEXT NOT NULL,
    dns_records JSONB NOT NULL DEFAULT '[]'::jsonb,
    verified_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (project_id, kind, value)
);

CREATE INDEX IF NOT EXISTS project_email_identities_project
    ON project_email_identities (project_id, created_at DESC);

CREATE TABLE IF NOT EXISTS project_email_messages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    from_address TEXT NOT NULL,
    to_address TEXT NOT NULL,
    subject TEXT NOT NULL,
    body_text TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'delivered' CHECK (status IN ('queued', 'delivered', 'bounced', 'complained', 'suppressed', 'failed')),
    error_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS project_email_messages_project_created
    ON project_email_messages (project_id, created_at DESC);

CREATE TABLE IF NOT EXISTS project_email_suppressions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    project_id UUID REFERENCES projects(id) ON DELETE SET NULL,
    email TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT 'manual' CHECK (reason IN ('manual', 'hard_bounce', 'spam_complaint', 'unsubscribe')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (org_id, email)
);

CREATE INDEX IF NOT EXISTS project_email_suppressions_org_created
    ON project_email_suppressions (org_id, created_at DESC);
