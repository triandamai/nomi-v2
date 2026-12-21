-- Project Files & Media library: uploaded files and virtual folders per project.

CREATE TABLE IF NOT EXISTS project_media_files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    folder TEXT NOT NULL DEFAULT '',
    name TEXT NOT NULL,
    is_folder BOOLEAN NOT NULL DEFAULT false,
    content_type TEXT NOT NULL DEFAULT 'application/octet-stream',
    category TEXT NOT NULL DEFAULT 'other' CHECK (category IN ('folder', 'image', 'document', 'media', 'other')),
    size_bytes BIGINT NOT NULL DEFAULT 0,
    storage_key TEXT,
    public_url TEXT,
    uploaded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (project_id, folder, name)
);

CREATE INDEX IF NOT EXISTS project_media_files_project_folder
    ON project_media_files (project_id, folder, is_folder DESC, created_at DESC);
