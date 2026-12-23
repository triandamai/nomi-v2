import { randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import postgres from 'postgres';

// Replies the fake model can't write: a reply from the crew with content blocks (clarifying
// questions, tables, views…), put straight into the e2e database, as the crew's turn would. A
// message with no sender identity is the crew's.

const DATABASE_URL = process.env.E2E_DATABASE_URL ?? 'postgres://nomi:nomi@localhost:5432/nomi_e2e_v2';

export async function seedReply(sessionId: string, reply: { content: string; agent?: string; blocks: unknown[] }): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const [row] = await sql`
			INSERT INTO messages (session_id, content, content_blocks, agent_display_name)
			VALUES (${sessionId}, ${reply.content}, ${sql.json(reply.blocks as never)}, ${reply.agent ?? 'Nomi'})
			RETURNING id`;
		return row.id as string;
	} finally {
		await sql.end();
	}
}

/** A notification for the person with this email, as the backend's own would land in their inbox. */
export async function seedNotification(email: string, notification: { kind?: string; title: string; body: string; link?: string; read?: boolean }): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const [row] = await sql`
			INSERT INTO notifications (user_id, kind, title, body, link, read_at)
			SELECT user_id, ${notification.kind ?? 'account'}, ${notification.title}, ${notification.body}, ${notification.link ?? null}, ${notification.read ? sql`now()` : null}
			FROM web_credentials WHERE email = ${email}
			RETURNING id`;
		return row.id as string;
	} finally {
		await sql.end();
	}
}

/** Usage the crew's turns would have recorded: tokens on a model, now (the fake model records none). */
export async function seedUsage(email: string, usage: { model: string; input: number; output: number; source?: 'nomi' | 'own_key'; costUsd?: number; agent?: string }): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`
			INSERT INTO llm_usage (user_id, source, model_label, provider, model_id, input_tokens, output_tokens, cost_usd, agent_type)
			SELECT user_id, ${usage.source ?? 'nomi'}, ${usage.model}, 'fake', ${usage.model}, ${usage.input}, ${usage.output}, ${usage.costUsd ?? 0}, ${usage.agent ?? null}
			FROM web_credentials WHERE email = ${email}`;
	} finally {
		await sql.end();
	}
}

/** A memory the crew kept, as its turn would have (a zero vector stands in for the embedding). */
export async function seedMemory(email: string, memory: { content: string; kind: string; weight?: number; learnedBy?: string }): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const [row] = await sql`
			INSERT INTO memory_items (user_id, content, kind, weight, embedding, learned_by)
			SELECT user_id, ${memory.content}, ${memory.kind}, ${memory.weight ?? 1}, array_fill(0::real, ARRAY[1536])::vector, ${memory.learnedBy ?? null}
			FROM web_credentials WHERE email = ${email}
			RETURNING id`;
		return row.id as string;
	} finally {
		await sql.end();
	}
}

/**
 * One of Nomi's own models (the fake one), as an admin would add it, unless there's one already:
 * the Included group on Models & providers lists them. A fresh database has none.
 */
export async function seedNomiModel(email: string): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`
			INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, is_default, updated_by)
			SELECT 'E2E default (fake)', 'fake', 'fake', ''::bytea, NOT EXISTS (SELECT 1 FROM admin_llm_models), user_id
			FROM web_credentials WHERE email = ${email}
			AND NOT EXISTS (SELECT 1 FROM admin_llm_models WHERE enabled)`;
	} finally {
		await sql.end();
	}
}

/** Versions of how Nomi speaks, oldest first, the last one in use, as its personality changes would leave them. */
export async function seedPersonality(email: string, descriptions: string[]): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const [person] = await sql`SELECT user_id FROM web_credentials WHERE email = ${email}`;
		const current = descriptions.length;
		await sql`
			INSERT INTO user_personality (user_id, description, current_version) VALUES (${person.user_id}, ${descriptions[current - 1]}, ${current})
			ON CONFLICT (user_id) DO UPDATE SET description = EXCLUDED.description, current_version = EXCLUDED.current_version`;
		for (const [index, description] of descriptions.entries()) {
			await sql`INSERT INTO user_personality_versions (user_id, version, description) VALUES (${person.user_id}, ${index + 1}, ${description})`;
		}
	} finally {
		await sql.end();
	}
}

/** A project's state as Koda's build leaves it (`building` once files are written, `ready` when it reports done). */
export async function setProjectStatus(id: string, status: 'planning' | 'building' | 'ready'): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`UPDATE projects SET status = ${status} WHERE id = ${id}`;
	} finally {
		await sql.end();
	}
}

/** Marks a project as published on Shipyard (its app named), as a first publish would. */
export async function markPublished(projectId: string): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`UPDATE projects SET shipyard_app = ${`e2e-${projectId.slice(0, 8)}`} WHERE id = ${projectId}`;
	} finally {
		await sql.end();
	}
}

/** What a published site has reported about itself: its visits (with where from) and forms sent. */
export async function siteHits(projectId: string): Promise<{ kind: string; referrer_host: string | null }[]> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		return (await sql`SELECT kind, referrer_host FROM site_hits WHERE project_id = ${projectId} ORDER BY id`) as unknown as { kind: string; referrer_host: string | null }[];
	} finally {
		await sql.end();
	}
}

/**
 * A publish of a project as Shipyard's webhook leaves it (Mobile Build — Workspace tools, step 4):
 * live or failed, with the failure's step, message and log where it failed. No Shipyard runs in
 * e2e, so a publish can't be started from the app; the deploy overview reads these rows as it is.
 */
export async function seedPublish(projectId: string, publish: { version: number; status: 'succeeded' | 'failed' | 'running'; url?: string; error?: string; failure?: Record<string, unknown>; minutesAgo?: number }): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const at = new Date(Date.now() - (publish.minutesAgo ?? 0) * 60_000);
		const finished = publish.status === 'running' ? null : new Date(at.getTime() + 41_000);
		const [row] = await sql`
			INSERT INTO project_publishes (project_id, environment, status, url, error, manifest, files_version, version, created_at, finished_at, failure)
			VALUES (${projectId}, 'production', ${publish.status}, ${publish.url ?? null}, ${publish.error ?? null}, ${sql.json({})}, ${publish.version}, ${publish.version}, ${at}, ${finished}, ${publish.failure ? sql.json(publish.failure as never) : null})
			RETURNING id`;
		return row.id as string;
	} finally {
		await sql.end();
	}
}

/** A plan a crew member wrote in a chat, one row per version (its markdown checklist), as the planning turn keeps them. */
export async function seedPlan(sessionId: string, email: string, plan: { title: string; versions: string[] }): Promise<{ agentSessionId: string; planId: string }> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const agentSessionId = crypto.randomUUID();
		let planId = '';
		for (const [index, content] of plan.versions.entries()) {
			const [row] = await sql`
				INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version)
				SELECT ${sessionId}, ${agentSessionId}, user_id, ${plan.title}, ${content}, ${index + 1}
				FROM web_credentials WHERE email = ${email}
				RETURNING id`;
			planId = row.id as string;
		}
		return { agentSessionId, planId };
	} finally {
		await sql.end();
	}
}

/** A crew session paused on an approval in a message, as the crew's turn leaves it (so deciding it is accepted). */
export async function seedPendingApproval(sessionId: string, email: string, messageId: string, agentType = 'workspace'): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`
			INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status, state)
			SELECT ${sessionId}, ci.id, ${agentType}, 'awaiting_approval', ${sql.json({ pending_approval_message_id: messageId, paused_for_approval: true })}
			FROM channel_identities ci JOIN web_credentials w ON w.user_id = ci.user_id
			WHERE w.email = ${email} LIMIT 1`;
	} finally {
		await sql.end();
	}
}

/** A Hevy connection, as connecting a key would leave it (the key itself is never read back). */
export async function seedHevy(email: string, accountName = 'e2e-lifts'): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`
			INSERT INTO health_connections (user_id, provider, api_key_encrypted, account_name)
			SELECT user_id, 'hevy', ''::bytea, ${accountName} FROM web_credentials WHERE email = ${email}`;
	} finally {
		await sql.end();
	}
}

/** Where the e2e backend keeps files on disk (it runs in ../backend without a bucket). */
const ATTACHMENTS_DIR = process.env.E2E_ATTACHMENTS_DIR ?? resolve('../backend/data/attachments');
/** A 2 × 2 PNG. */
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEklEQVR4nGP4z8DAwMDAwMDAAAAfAgP9h0y0pgAAAABJRU5ErkJggg==', 'base64');

/** An image Sora made for a chat, kept where `generate_image` keeps it; returns its file name. */
export async function seedDesignImage(sessionId: string): Promise<string> {
	const file = `${randomUUID()}.png`;
	const dir = join(ATTACHMENTS_DIR, 'design-images', sessionId);
	await mkdir(dir, { recursive: true });
	await writeFile(join(dir, file), PNG);
	return file;
}

/** A version Sora saved in a chat (a deck, a video…), its files kept as `save_preview` keeps them; its preview token. */
export async function seedDesignVersion(sessionId: string, email: string, version: { kind: 'design' | 'deck' | 'video'; title: string; files: { path: string; content: string; type: string }[] }): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const manifest = { direction_id: version.kind, kind: version.kind, title: version.title, pages: [{ path: 'index.html', title: version.title }], elements: [] };
		const [row] = await sql`
			INSERT INTO design_artifacts (session_id, agent_session_id, user_id, direction_id, version, manifest)
			SELECT ${sessionId}, ${randomUUID()}, user_id, ${version.kind}, COALESCE((SELECT MAX(version) FROM design_artifacts WHERE session_id = ${sessionId}), 0) + 1, ${sql.json(manifest)}
			FROM web_credentials WHERE email = ${email}
			RETURNING id, preview_token`;
		for (const file of version.files) {
			await sql`INSERT INTO design_artifact_files (artifact_id, path, content_type, content) VALUES (${row.id}, ${file.path}, ${file.type}, ${file.content})`;
		}
		return row.preview_token as string;
	} finally {
		await sql.end();
	}
}

export async function seedWorking(sessionId: string, agentType: string): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`UPDATE agent_sessions SET status = 'completed', ended_at = now() WHERE session_id = ${sessionId} AND status = 'active'`;
		await sql`
			INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status, current_phase)
			SELECT ${sessionId}, sender_channel_identity_id, ${agentType}, 'active', 'thinking'
			FROM messages WHERE session_id = ${sessionId} AND sender_channel_identity_id IS NOT NULL
			ORDER BY created_at LIMIT 1`;
	} finally {
		await sql.end();
	}
}

export async function nameProject(id: string, name: string): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`UPDATE projects SET name = ${name} WHERE id = ${id}`;
	} finally {
		await sql.end();
	}
}

export async function seedPublishRequest(projectId: string, email: string, note: string, files: string[] = []): Promise<string> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		const [row] = await sql`
			INSERT INTO publish_requests (project_id, requested_by, environment, note, files)
			SELECT ${projectId}, user_id, 'production', ${note}, ${files} FROM web_credentials WHERE email = ${email}
			RETURNING id`;
		return row.id as string;
	} finally {
		await sql.end();
	}
}

export async function finishRun(routineId: string, run: { status: 'done' | 'quiet' | 'failed' | 'waiting' | 'running'; summary?: string; hoursAgo?: number }): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	const at = new Date(Date.now() - (run.hoursAgo ?? 1) * 3_600_000);
	try {
		await sql`
			INSERT INTO routine_runs (job_id, trigger, status, summary, created_at, started_at, finished_at)
			VALUES (${routineId}, 'schedule', ${run.status}, ${run.summary ?? null}, ${at}, ${at}, ${run.status === 'waiting' || run.status === 'running' ? null : at})`;
	} finally {
		await sql.end();
	}
}

export async function runWaitsFor(routineId: string, ask: { session: string; message: string }): Promise<void> {
	const sql = postgres(DATABASE_URL, { max: 1, onnotice: () => {} });
	try {
		await sql`UPDATE scheduled_jobs SET session_id = ${ask.session} WHERE id = ${routineId}`;
		await sql`INSERT INTO routine_runs (job_id, trigger, status, approval_message_id, started_at) VALUES (${routineId}, 'schedule', 'waiting', ${ask.message}, now())`;
	} finally {
		await sql.end();
	}
}
