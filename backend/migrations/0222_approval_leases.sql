ALTER TABLE approval_resumes
    ADD COLUMN lease_until TIMESTAMPTZ,
    ADD COLUMN attempts INT NOT NULL DEFAULT 0;
