-- What a project is: a web app Rena plans and Koda builds, or a presentation or a video Sora makes.
-- Every project so far is a web app.
ALTER TABLE projects ADD COLUMN kind TEXT NOT NULL DEFAULT 'web' CHECK (kind IN ('web', 'presentation', 'video'));
