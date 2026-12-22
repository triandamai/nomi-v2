CREATE TABLE IF NOT EXISTS sora_lessons (
	id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
	summary TEXT NOT NULL CHECK (char_length(summary) BETWEEN 1 AND 280),
	proposed_summary TEXT NOT NULL,
	why TEXT NOT NULL DEFAULT '',
	vertical TEXT NOT NULL DEFAULT 'general',
	modality TEXT NOT NULL DEFAULT 'design',
	lesson_kind TEXT NOT NULL DEFAULT 'visual_qa_fix',
	origin TEXT NOT NULL DEFAULT '',
	status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'declined')),
	proposed_by TEXT NOT NULL,
	decided_by TEXT,
	decided_at TIMESTAMPTZ,
	created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS sora_lessons_summary_idx ON sora_lessons (lower(summary));
CREATE UNIQUE INDEX IF NOT EXISTS sora_lessons_proposed_summary_idx ON sora_lessons (lower(proposed_summary));
