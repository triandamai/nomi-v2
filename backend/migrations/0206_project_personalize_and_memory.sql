CREATE TABLE IF NOT EXISTS crew_personalize_instructions (
    scope TEXT NOT NULL CHECK (scope IN ('personal', 'organization', 'app')),
    scope_id UUID NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (scope, scope_id)
);

CREATE TABLE IF NOT EXISTS crew_memory_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    scope TEXT NOT NULL CHECK (scope IN ('app', 'organization')),
    scope_id UUID NOT NULL,
    filename TEXT NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (scope, scope_id, filename)
);

CREATE INDEX IF NOT EXISTS idx_crew_memory_docs_scope
    ON crew_memory_documents (scope, scope_id, filename);

CREATE TABLE IF NOT EXISTS crew_memory_revisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES crew_memory_documents(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    saved_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_crew_memory_revisions_doc
    ON crew_memory_revisions (document_id, created_at DESC);
