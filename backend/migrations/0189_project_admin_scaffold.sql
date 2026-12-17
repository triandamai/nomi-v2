-- Opt-in user admin dashboard module flag on projects.
-- When enabled during project creation, Nomi pre-scaffolds /admin layout, auth guard,
-- StatCard, and DataTable primitives so Koda only wires domain resources.
ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS include_admin BOOLEAN NOT NULL DEFAULT false;
