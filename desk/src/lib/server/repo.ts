import { addDays, today as jakartaToday } from '$lib/domain/dates';
import { DEFAULT_VOICE } from '$lib/domain/voice';
import { rotationDates, rotationOwner } from '$lib/domain/rotation';
import type { Activity, AgentRun, AgentStep, BudgetLine, Channel, DmLog, Idea, Item, Member, Post, Settings, User } from '$lib/domain/types';
import { hashToken, nameFromEmail, newToken } from './auth';
import { createHash } from 'node:crypto';
import { sql } from './db';
import { detectImageMime } from './image-mime';
import type { BudgetInput, IdeaInput, ItemInput, PostInput } from './validate';

type Row = Record<string, any>;
const d = (v: unknown) => (v instanceof Date ? `${v.getFullYear()}-${String(v.getMonth() + 1).padStart(2, '0')}-${String(v.getDate()).padStart(2, '0')}` : (v as string | null) ?? null);
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : (v as string));

const member = (r: Row): Member => ({
	id: r.id,
	name: r.name,
	email: r.email,
	isFounder: r.is_founder,
	active: r.active,
	hasAccount: !!r.has_account,
	canEditWiki: !!r.can_edit_wiki,
	avatarUrl: r.avatar_sha ? `/api/avatars/${r.id}?v=${String(r.avatar_sha).slice(0, 10)}` : null,
});
const post = (r: Row): Post => ({
	id: r.id, title: r.title, account: r.account, ownerId: r.owner_id, platform: r.platform, format: r.format, pillar: r.pillar, status: r.status,
	date: d(r.date), time: r.time, driveUrl: r.drive_url, postUrl: r.post_url, caption: r.caption, refs: r.refs ?? [], stats: r.stats, statsAt: r.stats_at ? ts(r.stats_at) : null,
	ideaId: r.idea_id, createdBy: r.created_by, createdAt: ts(r.created_at), updatedAt: ts(r.updated_at),
});
const idea = (r: Row): Idea => ({ id: r.id, text: r.text, refs: r.refs ?? [], pillar: r.pillar, platform: r.platform, status: r.status, votes: r.votes ?? [], authorId: r.author_id, createdAt: ts(r.created_at) });
const item = (r: Row): Item => ({ id: r.id, title: r.title, area: r.area, owner: r.owner, status: r.status, due: d(r.due), notes: r.notes, source: r.source, position: r.position });
const budget = (r: Row): BudgetLine => ({ id: r.id, item: r.item, forWho: r.for_who, qty: Number(r.qty), unit: Number(r.unit), currency: r.currency, period: r.period, paidBy: r.paid_by, status: r.status, notes: r.notes, position: r.position });
const channel = (r: Row): Channel => ({ id: r.id, account: r.account, platform: r.platform, focus: r.focus ?? [], actions: r.actions ?? [], best: r.best, notes: r.notes, position: r.position });

// ---------- workspace ----------
export async function getSettings(): Promise<Settings> {
	const [r] = await sql()`SELECT value FROM settings WHERE id = 1`;
	const s = r.value as Settings;
	// "▶ 48:00" links on plan items open this recording at that moment (private, so set per deployment).
	const url = process.env.DESK_MEETING_URL;
	return { ...s, voice: s.voice || DEFAULT_VOICE, meetingUrl: url && url.startsWith('https://') ? url : s.meetingUrl };
}
export async function updateSettings(patch: Partial<Settings>) {
	await sql()`UPDATE settings SET value = value || ${sql().json(patch as never)} WHERE id = 1`;
}

export async function loadWorkspace(day = jakartaToday()) {
	const db = sql();
	const [members, posts, ideas, items, budgetLines, channels, dms, activity, settings] = await Promise.all([
		db`SELECT m.*, EXISTS (SELECT 1 FROM users u WHERE u.member_id = m.id AND NOT u.disabled) AS has_account, a.sha256 AS avatar_sha FROM members m LEFT JOIN member_avatars a ON a.member_id = m.id ORDER BY m.id`,
		db`SELECT * FROM posts ORDER BY date NULLS LAST, time, id`,
		db`SELECT * FROM ideas ORDER BY created_at DESC`,
		db`SELECT * FROM items ORDER BY position, id`,
		db`SELECT * FROM budget_lines ORDER BY position, id`,
		db`SELECT * FROM channels ORDER BY position, id`,
		db`SELECT * FROM dm_logs WHERE date >= ${addDays(day, -42)}`,
		db`SELECT * FROM activity ORDER BY at DESC LIMIT 40`,
		getSettings(),
	]);
	return {
		members: members.map(member),
		posts: posts.map(post),
		ideas: ideas.map(idea),
		items: items.map(item),
		budget: budgetLines.map(budget),
		channels: channels.map(channel),
		dms: dms.map((r): DmLog => ({ memberId: r.member_id, date: d(r.date)!, count: r.count })),
		activity: activity.map((r): Activity => ({ id: Number(r.id), actorId: r.actor_id, summary: r.summary, href: r.href, at: ts(r.at) })),
		settings,
		today: day,
	};
}
export type Workspace = Awaited<ReturnType<typeof loadWorkspace>>;

export async function log(actorId: number | null, summary: string, href: string | null = null) {
	await sql()`INSERT INTO activity (actor_id, summary, href) VALUES (${actorId}, ${summary.slice(0, 300)}, ${href})`;
	await sql()`DELETE FROM activity WHERE id < (SELECT id FROM activity ORDER BY id DESC OFFSET 500 LIMIT 1)`;
}

/** Keeps @nomibuild slots on the calendar four weeks ahead. Each day is generated once, ever. */
export async function ensureRotation(day = jakartaToday(), weeks = 5) {
	const s = await getSettings();
	const from = s.rotationFilledUntil && s.rotationFilledUntil >= day ? addDays(s.rotationFilledUntil, 1) : day;
	const slots = rotationDates(s, from, weeks).filter((x) => x.date <= addDays(day, weeks * 7 - 1));
	if (!slots.length) return 0;
	const db = sql();
	let made = 0;
	for (const x of slots) {
		const r = await db`INSERT INTO posts (title, account, owner_id, platform, format, status, date, time, slot_date)
			VALUES ('@nomibuild post (topic TBD)', 'nomi', ${x.ownerId}, 'TikTok', 'Video', 'scheduled', ${x.date}, ${x.time}, ${x.date})
			ON CONFLICT (slot_date) DO NOTHING`;
		made += r.count;
	}
	await updateSettings({ rotationFilledUntil: slots[slots.length - 1].date });
	return made;
}

/** After the rotation order changes, future slots nobody has claimed yet (topic still TBD) follow the new order. */
export async function reflowRotation(day = jakartaToday()) {
	const s = await getSettings();
	const db = sql();
	const rows = await db`SELECT id, slot_date FROM posts WHERE slot_date >= ${day} AND title = '@nomibuild post (topic TBD)' AND status <> 'posted'`;
	for (const r of rows) {
		await db`UPDATE posts SET owner_id = ${rotationOwner(s, r.slot_date)} WHERE id = ${r.id}`;
	}
	return rows.length;
}

// ---------- posts ----------
const postCols = (p: PostInput) => ({
	title: p.title, account: p.account, owner_id: p.ownerId, platform: p.platform, format: p.format, pillar: p.pillar, status: p.status,
	date: p.date, time: p.time, drive_url: p.driveUrl, post_url: p.postUrl, caption: p.caption, refs: p.refs, idea_id: p.ideaId,
});
export async function createPost(p: PostInput, by: number | null) {
	const db = sql();
	const [r] = await db`INSERT INTO posts ${db({ ...postCols(p), stats: p.stats ? db.json(p.stats) : null, stats_at: p.stats ? new Date() : null, created_by: by })} RETURNING *`;
	if (p.ideaId) await db`UPDATE ideas SET status = 'planned' WHERE id = ${p.ideaId} AND status = 'open'`;
	return post(r);
}
export async function updatePost(id: number, p: PostInput) {
	const db = sql();
	const [old] = await db`SELECT stats FROM posts WHERE id = ${id}`;
	if (!old) return null;
	const statsChanged = JSON.stringify(old.stats ?? null) !== JSON.stringify(p.stats ?? null);
	const cols = { ...postCols(p), stats: p.stats ? db.json(p.stats) : null, updated_at: new Date(), ...(statsChanged ? { stats_at: p.stats ? new Date() : null } : {}) };
	const [r] = await db`UPDATE posts SET ${db(cols)} WHERE id = ${id} RETURNING *`;
	return post(r);
}
export async function setPostStatus(id: number, status: 'draft' | 'scheduled' | 'posted', day: string) {
	const [r] = await sql()`UPDATE posts SET status = ${status}, date = CASE WHEN ${status} = 'posted' AND (date IS NULL OR date > ${day}) THEN ${day}::date ELSE date END, updated_at = now() WHERE id = ${id} RETURNING *`;
	return r ? post(r) : null;
}
export async function deletePost(id: number) {
	const [r] = await sql()`DELETE FROM posts WHERE id = ${id} RETURNING title`;
	return r?.title as string | undefined;
}

// ---------- ideas ----------
export async function createIdea(i: IdeaInput, authorId: number | null) {
	const [r] = await sql()`INSERT INTO ideas (text, refs, pillar, platform, status, author_id) VALUES (${i.text}, ${i.refs}, ${i.pillar}, ${i.platform}, 'open', ${authorId}) RETURNING *`;
	return idea(r);
}
export async function updateIdea(id: number, i: IdeaInput) {
	const [r] = await sql()`UPDATE ideas SET text = ${i.text}, refs = ${i.refs}, pillar = ${i.pillar}, platform = ${i.platform}, status = ${i.status} WHERE id = ${id} RETURNING *`;
	return r ? idea(r) : null;
}
export async function toggleVote(id: number, memberId: number) {
	const [r] = await sql()`UPDATE ideas SET votes = CASE WHEN ${memberId} = ANY(votes) THEN array_remove(votes, ${memberId}) ELSE array_append(votes, ${memberId}) END WHERE id = ${id} RETURNING *`;
	return r ? idea(r) : null;
}
export async function deleteIdea(id: number) {
	await sql()`DELETE FROM ideas WHERE id = ${id}`;
}

// ---------- plan & budget ----------
export async function createItem(i: ItemInput) {
	const [r] = await sql()`INSERT INTO items (title, area, owner, status, due, notes, position) VALUES (${i.title}, ${i.area}, ${i.owner}, ${i.status}, ${i.due}, ${i.notes}, (SELECT coalesce(max(position), 0) + 1 FROM items)) RETURNING *`;
	return item(r);
}
export async function updateItem(id: number, i: Partial<ItemInput>) {
	const db = sql();
	const cols = Object.fromEntries(Object.entries(i).filter(([, v]) => v !== undefined));
	if (!Object.keys(cols).length) return null;
	const [r] = await db`UPDATE items SET ${db(cols)} WHERE id = ${id} RETURNING *`;
	return r ? item(r) : null;
}
export async function deleteItem(id: number) {
	await sql()`DELETE FROM items WHERE id = ${id}`;
}
export async function createBudget(b: BudgetInput) {
	const db = sql();
	const [r] = await db`INSERT INTO budget_lines (item, for_who, qty, unit, currency, period, paid_by, notes, status, position)
		VALUES (${b.item}, ${b.forWho}, ${b.qty}, ${b.unit}, ${b.currency}, ${b.period}, ${b.paidBy}, ${b.notes}, ${b.status}, (SELECT coalesce(max(position), 0) + 1 FROM budget_lines)) RETURNING *`;
	return budget(r);
}
export async function setBudgetStatus(id: number, status: BudgetInput['status']) {
	await sql()`UPDATE budget_lines SET status = ${status} WHERE id = ${id}`;
}
export async function deleteBudget(id: number) {
	await sql()`DELETE FROM budget_lines WHERE id = ${id}`;
}

// ---------- agent runs ----------
const run = (r: Row): AgentRun => ({
	id: Number(r.id), memberId: r.member_id, prompt: r.prompt, reply: r.reply, steps: r.steps ?? [], status: r.status, model: r.model,
	costUsd: Number(r.cost_usd), inputTokens: r.input_tokens, outputTokens: r.output_tokens, createdAt: ts(r.created_at),
});
export async function startRun(userId: number, memberId: number | null, prompt: string, model: string) {
	const [r] = await sql()`INSERT INTO agent_runs (user_id, member_id, prompt, model) VALUES (${userId}, ${memberId}, ${prompt}, ${model}) RETURNING id`;
	return Number(r.id);
}
export async function finishRun(id: number, f: { reply: string; steps: AgentStep[]; status: 'done' | 'error'; inputTokens: number; outputTokens: number; costUsd: number; model?: string }) {
	const db = sql();
	await db`UPDATE agent_runs SET reply = ${f.reply}, steps = ${db.json(f.steps as never)}, status = ${f.status}, input_tokens = ${f.inputTokens}, output_tokens = ${f.outputTokens}, cost_usd = ${f.costUsd}, model = coalesce(nullif(${f.model ?? ''}, ''), model), finished_at = now() WHERE id = ${id}`;
}
export async function recentRuns(limit = 20) {
	const rows = await sql()`SELECT * FROM agent_runs ORDER BY created_at DESC LIMIT ${limit}`;
	return rows.map(run);
}
export async function runsInLastHour(userId: number) {
	const [r] = await sql()`SELECT count(*)::int AS n FROM agent_runs WHERE user_id = ${userId} AND created_at > now() - interval '1 hour'`;
	return r.n as number;
}

// ---------- DMs ----------
export async function setDms(memberId: number, date: string, count: number) {
	const c = Math.max(0, Math.min(1000, Math.round(count)));
	await sql()`INSERT INTO dm_logs (member_id, date, count) VALUES (${memberId}, ${date}, ${c}) ON CONFLICT (member_id, date) DO UPDATE SET count = EXCLUDED.count`;
}

// ---------- people, accounts, sessions ----------
const SESSION_DAYS = 30;
export const userRow = (r: Row): User => {
	const isFounder = !!r.is_founder;
	const canEditWiki = r.role === 'admin' || isFounder || !!r.member_can_edit_wiki || !!r.can_edit_wiki;
	return { id: r.id, email: r.email, name: r.name, role: r.role, memberId: r.member_id, mustReset: !!r.must_reset, isFounder, canEditWiki };
};
/** Stored for accounts with no password of their own yet; it matches no password. */
const NO_PASSWORD = '!';

async function selectUserById(id: number) {
	const [r] = await sql()`
		SELECT u.*, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki
		FROM users u
		LEFT JOIN members m ON m.id = u.member_id
		WHERE u.id = ${id}`;
	return r ? userRow(r) : null;
}

export async function userCount() {
	const [r] = await sql()`SELECT count(*)::int AS n FROM users`;
	return r.n as number;
}
export async function findUserForLogin(email: string) {
	const [r] = await sql()`
		SELECT u.*, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki
		FROM users u
		LEFT JOIN members m ON m.id = u.member_id
		WHERE u.email = ${email} AND NOT u.disabled`;
	return r ? { user: userRow(r), hash: r.password_hash as string } : null;
}
/** Any account for this address, including turned-off ones. */
export async function findAccount(email: string) {
	const [r] = await sql()`
		SELECT u.*, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki
		FROM users u
		LEFT JOIN members m ON m.id = u.member_id
		WHERE u.email = ${email}`;
	return r ? { user: userRow(r), hash: r.password_hash as string, mustReset: !!r.must_reset, disabled: !!r.disabled } : null;
}
/**
 * First sign-in with the default password: makes the account, linked to the roster member with that
 * address or first name (if they have no account yet). The very first account is the admin.
 * Returns null when the address already has an account.
 */
export async function claimAccount(email: string) {
	const db = sql();
	const name = nameFromEmail(email);
	const [m] = await db`
		SELECT id, name FROM members
		WHERE (email = ${email} OR lower(name) = ${name.toLowerCase()})
		  AND NOT EXISTS (SELECT 1 FROM users WHERE member_id = members.id)
		ORDER BY (email = ${email}) DESC NULLS LAST LIMIT 1`;
	const [r] = await db`
		INSERT INTO users (email, name, password_hash, role, member_id, must_reset)
		VALUES (${email}, ${m?.name ?? name}, ${NO_PASSWORD},
		        CASE WHEN EXISTS (SELECT 1 FROM users) THEN 'member' ELSE 'admin' END, ${m?.id ?? null}, true)
		ON CONFLICT DO NOTHING RETURNING id`;
	if (!r) return null;
	if (m) await db`UPDATE members SET email = ${email} WHERE id = ${m.id}`;
	return await selectUserById(r.id);
}
/** An admin sends an account back to the default password; it must choose a new one at next sign-in. */
export async function resetToDefault(id: number) {
	await sql()`UPDATE users SET password_hash = ${NO_PASSWORD}, must_reset = true WHERE id = ${id}`;
	await sql()`DELETE FROM sessions WHERE user_id = ${id}`;
}
export async function createUser(email: string, name: string, hash: string, role: 'admin' | 'member', memberId: number | null) {
	const db = sql();
	const [r] = await db`INSERT INTO users (email, name, password_hash, role, member_id) VALUES (${email}, ${name}, ${hash}, ${role}, ${memberId}) RETURNING id`;
	if (memberId) await db`UPDATE members SET email = ${email} WHERE id = ${memberId}`;
	return (await selectUserById(r.id))!;
}
export async function createSession(userId: number) {
	const token = newToken();
	const expires = new Date(Date.now() + SESSION_DAYS * 864e5);
	await sql()`INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (${hashToken(token)}, ${userId}, ${expires})`;
	await sql()`UPDATE users SET last_login_at = now() WHERE id = ${userId}`;
	return { token, expires };
}
export async function sessionUser(token: string) {
	const [r] = await sql()`
		SELECT u.*, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki
		FROM sessions s
		JOIN users u ON u.id = s.user_id
		LEFT JOIN members m ON m.id = u.member_id
		WHERE s.token_hash = ${hashToken(token)} AND s.expires_at > now() AND NOT u.disabled`;
	return r ? userRow(r) : null;
}
export async function deleteSession(token: string) {
	await sql()`DELETE FROM sessions WHERE token_hash = ${hashToken(token)}`;
}
export async function setPassword(userId: number, hash: string) {
	await sql()`UPDATE users SET password_hash = ${hash}, must_reset = false WHERE id = ${userId}`;
	await sql()`DELETE FROM sessions WHERE user_id = ${userId}`;
}

export async function listAccounts() {
	const rows = await sql()`
		SELECT u.id, u.email, u.name, u.role, u.member_id, u.disabled, u.must_reset, u.last_login_at,
		       u.can_edit_wiki, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki
		FROM users u
		LEFT JOIN members m ON m.id = u.member_id
		ORDER BY u.id`;
	return rows.map((r) => ({ ...userRow(r), disabled: r.disabled as boolean, lastLoginAt: r.last_login_at ? ts(r.last_login_at) : null }));
}
export async function setAccountDisabled(id: number, disabled: boolean) {
	await sql()`UPDATE users SET disabled = ${disabled} WHERE id = ${id}`;
	if (disabled) await sql()`DELETE FROM sessions WHERE user_id = ${id}`;
}
export async function listInvites() {
	const rows = await sql()`SELECT token_hash, email, member_id, role, expires_at, created_at FROM invites WHERE used_at IS NULL AND expires_at > now() ORDER BY created_at DESC`;
	return rows.map((r) => ({ id: (r.token_hash as string).slice(0, 12), email: r.email as string, memberId: r.member_id as number | null, role: r.role as string, expiresAt: ts(r.expires_at) }));
}
export async function createInvite(email: string, memberId: number | null, role: 'admin' | 'member', by: number) {
	const token = newToken();
	await sql()`DELETE FROM invites WHERE email = ${email} AND used_at IS NULL`;
	await sql()`INSERT INTO invites (token_hash, email, member_id, role, created_by, expires_at) VALUES (${hashToken(token)}, ${email}, ${memberId}, ${role}, ${by}, ${new Date(Date.now() + 7 * 864e5)})`;
	return token;
}
export async function revokeInvite(idPrefix: string) {
	await sql()`DELETE FROM invites WHERE left(token_hash, 12) = ${idPrefix} AND used_at IS NULL`;
}
export async function findInvite(token: string) {
	const [r] = await sql()`SELECT i.*, m.name AS member_name FROM invites i LEFT JOIN members m ON m.id = i.member_id WHERE i.token_hash = ${hashToken(token)} AND i.used_at IS NULL AND i.expires_at > now()`;
	return r ? { email: r.email as string, memberId: r.member_id as number | null, role: r.role as 'admin' | 'member', memberName: (r.member_name as string | null) ?? null } : null;
}
export async function useInvite(token: string) {
	const r = await sql()`UPDATE invites SET used_at = now() WHERE token_hash = ${hashToken(token)} AND used_at IS NULL AND expires_at > now()`;
	return r.count === 1;
}
export async function addMember(name: string, isFounder: boolean) {
	const db = sql();
	const [r] = await db`INSERT INTO members (name, is_founder, can_edit_wiki) VALUES (${name}, ${isFounder}, ${isFounder}) RETURNING *`;
	return member(r);
}
export async function updateMember(id: number, patch: { isFounder?: boolean; active?: boolean; canEditWiki?: boolean }) {
	const db = sql();
	if (patch.isFounder !== undefined) {
		await db`UPDATE members SET is_founder = ${patch.isFounder}, can_edit_wiki = CASE WHEN ${patch.isFounder} THEN true ELSE can_edit_wiki END WHERE id = ${id}`;
	}
	if (patch.active !== undefined) await db`UPDATE members SET active = ${patch.active} WHERE id = ${id}`;
	if (patch.canEditWiki !== undefined) await db`UPDATE members SET can_edit_wiki = ${patch.canEditWiki} WHERE id = ${id}`;
}
export async function setUserWikiAccess(userId: number, canEditWiki: boolean) {
	const db = sql();
	const [u] = await db`UPDATE users SET can_edit_wiki = ${canEditWiki} WHERE id = ${userId} RETURNING member_id`;
	if (u?.member_id) {
		await db`UPDATE members SET can_edit_wiki = ${canEditWiki} WHERE id = ${u.member_id}`;
	}
}

export class ProfileError extends Error {
	constructor(
		public field: 'name' | 'avatar',
		message: string,
	) {
		super(message);
	}
}

const MAX_AVATAR_BYTES = 2 * 1024 * 1024;

export async function updateProfileName(userId: number, memberId: number | null, raw: string) {
	const name = raw.trim().replace(/\s+/g, ' ');
	if (name.length < 2) throw new ProfileError('name', 'Use at least 2 characters.');
	if (name.length > 60) throw new ProfileError('name', 'Keep your name under 60 characters.');
	if (memberId) {
		const [taken] = await sql()`SELECT 1 FROM members WHERE lower(name) = lower(${name}) AND id <> ${memberId}`;
		if (taken) throw new ProfileError('name', 'Someone on the team already uses that name.');
	}
	await sql().begin(async (tx) => {
		await tx`UPDATE users SET name = ${name} WHERE id = ${userId}`;
		if (memberId) await tx`UPDATE members SET name = ${name} WHERE id = ${memberId}`;
	});
	return name;
}

export async function setMemberAvatar(memberId: number, bytes: Uint8Array) {
	if (!bytes.byteLength) throw new ProfileError('avatar', 'That file is empty.');
	if (bytes.byteLength > MAX_AVATAR_BYTES) throw new ProfileError('avatar', 'Use a picture under 2 MB.');
	const mimeType = detectImageMime(bytes);
	if (!mimeType) throw new ProfileError('avatar', 'Use a JPG, PNG, WebP or GIF picture.');
	const sha256 = createHash('sha256').update(bytes).digest('hex');
	await sql()`
		INSERT INTO member_avatars (member_id, mime_type, sha256, data)
		VALUES (${memberId}, ${mimeType}, ${sha256}, ${Buffer.from(bytes)})
		ON CONFLICT (member_id) DO UPDATE SET mime_type = EXCLUDED.mime_type, sha256 = EXCLUDED.sha256, data = EXCLUDED.data, updated_at = now()`;
	return `/api/avatars/${memberId}?v=${sha256.slice(0, 10)}`;
}

export async function removeMemberAvatar(memberId: number) {
	await sql()`DELETE FROM member_avatars WHERE member_id = ${memberId}`;
}

export async function getMemberAvatar(memberId: number): Promise<{ data: Uint8Array; mimeType: string; sha256: string } | null> {
	const [r] = await sql()`SELECT mime_type, sha256, data FROM member_avatars WHERE member_id = ${memberId}`;
	return r ? { data: r.data as Uint8Array, mimeType: String(r.mime_type), sha256: String(r.sha256) } : null;
}
