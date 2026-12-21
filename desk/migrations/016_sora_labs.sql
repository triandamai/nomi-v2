CREATE TABLE IF NOT EXISTS sora_references (
	slug TEXT PRIMARY KEY,
	name TEXT NOT NULL DEFAULT '',
	title TEXT NOT NULL DEFAULT '',
	source_url TEXT NOT NULL DEFAULT '',
	vertical TEXT NOT NULL DEFAULT 'general',
	tier TEXT NOT NULL DEFAULT 'standard',
	mode TEXT NOT NULL DEFAULT 'dark',
	summary TEXT NOT NULL DEFAULT '',
	best_for TEXT NOT NULL DEFAULT '',
	ground_hex TEXT,
	surface_hex TEXT,
	ink_hex TEXT,
	accent_hex TEXT,
	tags JSONB NOT NULL DEFAULT '[]'::jsonb,
	metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
	brand_system JSONB NOT NULL DEFAULT '{}'::jsonb,
	normalized_brand_system JSONB NOT NULL DEFAULT '{}'::jsonb,
	taste_card TEXT NOT NULL DEFAULT '',
	hero_mime TEXT,
	hero_sha256 TEXT,
	hero_bytes BYTEA,
	updated_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
	created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
	updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS sora_references_filter_idx ON sora_references (vertical, mode, tier);

CREATE TABLE IF NOT EXISTS sora_votes (
	event_id TEXT PRIMARY KEY,
	voter_user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
	expert_id TEXT NOT NULL,
	expert_name TEXT NOT NULL DEFAULT '',
	expert_role TEXT,
	vote_source TEXT NOT NULL DEFAULT 'human_expert' CHECK (vote_source IN ('human_expert', 'ai_judge')),
	mode TEXT NOT NULL CHECK (mode IN ('pairwise', 'single_swipe')),
	subject_type TEXT NOT NULL DEFAULT 'reference' CHECK (subject_type IN ('reference', 'sora_gen')),
	scenario_id TEXT,
	pair_id TEXT,
	winner_id TEXT,
	loser_id TEXT,
	candidate_id TEXT,
	verdict TEXT NOT NULL CHECK (verdict IN ('approve', 'reject', 'super_like', 'tie', 'left', 'right')),
	reason_tags JSONB NOT NULL DEFAULT '[]'::jsonb,
	comment TEXT NOT NULL DEFAULT '',
	voted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
	created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS sora_votes_source_time_idx ON sora_votes (vote_source, voted_at DESC);
CREATE INDEX IF NOT EXISTS sora_votes_voter_scenario_idx ON sora_votes (voter_user_id, scenario_id);
CREATE INDEX IF NOT EXISTS sora_votes_expert_idx ON sora_votes (expert_id);

CREATE TABLE IF NOT EXISTS sora_tournaments (
	id TEXT PRIMARY KEY,
	is_latest BOOLEAN NOT NULL DEFAULT true,
	judge_mode TEXT NOT NULL DEFAULT 'forensic',
	total_candidates INTEGER NOT NULL DEFAULT 0,
	pod_size INTEGER NOT NULL DEFAULT 10,
	champion_slug TEXT,
	payload JSONB NOT NULL DEFAULT '{}'::jsonb,
	created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
	created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
	updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS sora_tournaments_latest_idx ON sora_tournaments (is_latest, updated_at DESC);
