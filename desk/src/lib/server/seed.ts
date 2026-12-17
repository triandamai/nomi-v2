import { createHash } from 'node:crypto';
import type postgres from 'postgres';
import type { Settings } from '$lib/domain/types';
import { GTM_PROJECT_SEED, KAN_PROJECT_SEED, KAN_SEED_ISSUES } from '$lib/domain/projects-seed';
import { WIKI_SEED_CHAPTERS, type WikiSeedChapter } from '$lib/domain/wiki-seed';

type Sql = ReturnType<typeof postgres>;

/**
 * The plan agreed in the 1 Dec 2026 go-to-market meeting and on its whiteboard. Written only into
 * an empty database, so nothing the team changes is ever overwritten.
 */
const TEAM = [
	{ name: 'Mario', founder: true },
	{ name: 'Trian', founder: true },
	{ name: 'Brama', founder: true },
	{ name: 'Herry', founder: true },
	{ name: 'Alfi', founder: false },
	{ name: 'Azdi', founder: false },
];

const ITEMS: [string, string, string, string, string, number | null][] = [
	// title, area, owner, status, notes, meeting second
	['Get DOKU payment gateway verified', 'launch', 'Mario', 'doing', 'Documents resubmitted after DOKU asked for photos of the physical business. Keep monitoring.', 2880],
	['Finalize pricing', 'launch', 'Unassigned', 'todo', 'Not final yet; needs to be settled soon.', 2700],
	['Research cost-efficient AI models', 'launch', 'Trian', 'todo', 'Test cheaper models (e.g. DeepMind, OpenCode) to cut cost. AI budget still to be discussed.', 2700],
	['Make the platform stable enough for a traffic spike', 'launch', 'Unassigned', 'todo', 'Public launch is held until the platform is stable.', 2700],
	['Start @nomibuild on Instagram & TikTok at 4 posts a week', 'content', 'Unassigned', 'todo', 'Slots: Tue & Thu 17–20, Sat 09–12, Sun 11–14, rotating through the team.', 1801],
	['Create and share the content calendar & founder guidance PDF', 'content', 'Mario', 'todo', 'Social media content guide for founders.', 4215],
	['Founders post personal content 3× a week', 'content', 'All founders', 'todo', 'Trian, Brama, Mario, Herry. Weekly: 3 reels + 3 X posts.', 1740],
	['Founders DM 10 people a day', 'content', 'All founders', 'todo', 'Build connections on X; use the Grok bot.', null],
	['Compile trial founders list; X Blue + Grok bot DM template', 'content', 'Unassigned', 'todo', '', 4434],
	['Buy CapCut Pro for 2 editors', 'tools', 'Brama', 'todo', 'Individual subscriptions, Rp300k/year each.', 3840],
	['Buy X Premium (blue tick + Grok) for 4 founders', 'tools', 'All founders', 'todo', '$30/month per founder. Costs shared and logged for reimbursement.', 3960],
	['Buy blue tick for @nomibuild Instagram', 'tools', 'Unassigned', 'todo', 'Price not discussed yet.', null],
	['Fix staging/admin errors; deploy legal-docs CRUD', 'ops', 'Trian', 'doing', '', 3170],
	['Ship T&C and Privacy Policy to production', 'ops', 'Trian', 'blocked', 'Ready on staging admin; waiting on the production PR.', 2941],
	['Share the final legal documents', 'ops', 'Mario', 'todo', '', 4380],
	['Share virtual office options in the group', 'ops', 'Unassigned', 'todo', 'Official address for legal and credibility. Discounted package Rp4M; confirm details and cost.', 290],
	['Set up an expense-tracking module in Nomi', 'ops', 'Unassigned', 'todo', 'For logging founder-paid costs to reimburse later.', 4130],
];

const CHANNELS: [string, string, string[], string[], string, string][] = [
	['nomi', 'Instagram', ['Our daily life (reels)', 'Reshare TikTok'], ['Buy blue tick'], '11–14 · 17–21', ''],
	['nomi', 'TikTok', ['UGC', 'UMKM stories', 'Relatable language'], [], '17–20 · Sun 09–12', ''],
	['nomi', 'X', ['Discussion & sharing', 'Threads', 'Text-heavy'], [], '', ''],
	['nomi', 'LinkedIn', ['Achievements'], [], '', ''],
	['personal', 'IG / TikTok', ['Memes', 'Tips & tricks', 'Soft selling', 'Reshare Nomi content'], [], '', ''],
	['personal', 'X', ['Discussion & sharing', 'Tech/design threads', 'Build connections', 'Grok bot'], ['Buy blue tick'], '', 'Trian, Brama, Mario, Herry'],
	['personal', 'LinkedIn', ['Achievements', 'Reshare X threads'], [], '', ''],
];

const BUDGET: [string, string, number, number, string, string, string, string][] = [
	['CapCut Pro', '2 editors', 2, 300000, 'IDR', 'year', 'Brama', 'Individual subscriptions'],
	['X Premium (Grok)', 'Trian, Brama, Mario, Herry', 4, 30, 'USD', 'month', 'Founders (shared)', '$30/month per founder'],
	['Virtual office', 'Company address', 1, 4000000, 'IDR', 'once', '', 'Discounted package; confirm details, term and cost'],
];

export async function seed(db: Sql) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM members`;
	if (count > 0) return;

	const ids: Record<string, number> = {};
	for (const m of TEAM) {
		const [row] = await db`INSERT INTO members (name, is_founder, can_edit_wiki) VALUES (${m.name}, ${m.founder}, ${m.founder}) RETURNING id`;
		ids[m.name] = row.id;
	}
	const settings: Settings = {
		slots: [
			{ day: 'Tue', time: '17.00–20.00' },
			{ day: 'Thu', time: '17.00–20.00' },
			{ day: 'Sat', time: '09.00–12.00' },
			{ day: 'Sun', time: '11.00–14.00' },
		],
		anchor: '2026-11-30',
		rotation: TEAM.map((m) => ids[m.name]),
		targets: { reels: 3, x: 3, days: 3, dm: 10 },
		rotationFilledUntil: null,
		// The recording is private: its link comes from the deployment, never from the repository.
		meetingUrl: null,
	};
	await db`INSERT INTO settings (id, value) VALUES (1, ${db.json(settings)}) ON CONFLICT (id) DO NOTHING`;
	for (const [i, [title, area, owner, status, notes, source]] of ITEMS.entries())
		await db`INSERT INTO items (title, area, owner, status, notes, source, position) VALUES (${title}, ${area}, ${owner}, ${status}, ${notes}, ${source}, ${i})`;
	for (const [i, [account, platform, focus, actions, best, notes]] of CHANNELS.entries())
		await db`INSERT INTO channels (account, platform, focus, actions, best, notes, position) VALUES (${account}, ${platform}, ${focus}, ${actions}, ${best}, ${notes}, ${i})`;
	for (const [i, [item, forWho, qty, unit, currency, period, paidBy, notes]] of BUDGET.entries())
		await db`INSERT INTO budget_lines (item, for_who, qty, unit, currency, period, paid_by, notes, position) VALUES (${item}, ${forWho}, ${qty}, ${unit}, ${currency}, ${period}, ${paidBy}, ${notes}, ${i})`;
}

const INITIAL_NOTE = 'Initial verified handbook';

type PageContent = { title: string; summary: string; body: string };
type SeededPage = PageContent & { id: number; seed_hash: string | null; edits: number };

function seedHash(page: PageContent) {
	return createHash('sha256').update(JSON.stringify([page.title, page.summary, page.body])).digest('hex');
}

export async function seedWiki(db: Sql, chapters: WikiSeedChapter[] = WIKI_SEED_CHAPTERS) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM wiki_pages`;
	if (count === 0) await insertHandbook(db, chapters);
	else await updateChaptersNobodyEdited(db, chapters);
}

async function insertHandbook(db: Sql, chapters: WikiSeedChapter[]) {
	for (const chapter of chapters) {
		const [page] = await db`
			INSERT INTO wiki_pages (slug, space, audience, title, summary, body, brain_tab, position, seed_hash)
			VALUES (${chapter.slug}, ${chapter.space}, ${chapter.audience}, ${chapter.title}, ${chapter.summary}, ${chapter.body}, ${chapter.brainTab}, ${chapter.position}, ${seedHash(chapter)})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id`;
		if (page) {
			await db`
				INSERT INTO wiki_revisions (page_id, title, summary, body, note)
				VALUES (${page.id}, ${chapter.title}, ${chapter.summary}, ${chapter.body}, ${INITIAL_NOTE})`;
		}
	}
}

async function updateChaptersNobodyEdited(db: Sql, chapters: WikiSeedChapter[]) {
	for (const chapter of chapters) {
		const hash = seedHash(chapter);
		const [page] = await db<SeededPage[]>`
			SELECT p.id, p.title, p.summary, p.body, p.seed_hash,
			       (SELECT count(*)::int FROM wiki_revisions r WHERE r.page_id = p.id AND r.note <> ${INITIAL_NOTE}) AS edits
			FROM wiki_pages p WHERE p.slug = ${chapter.slug}`;
		if (!page || page.seed_hash === hash) continue;

		const current = seedHash(page);
		if (current === hash) {
			await db`UPDATE wiki_pages SET seed_hash = ${hash} WHERE id = ${page.id}`;
			continue;
		}
		const nobodyEdited = page.seed_hash ? current === page.seed_hash : page.edits === 0;
		if (!nobodyEdited) continue;

		await db`
			UPDATE wiki_pages
			SET title = ${chapter.title}, summary = ${chapter.summary}, body = ${chapter.body}, seed_hash = ${hash}, updated_at = now()
			WHERE id = ${page.id}`;
		await db`
			INSERT INTO wiki_revisions (page_id, title, summary, body, note)
			VALUES (${page.id}, ${chapter.title}, ${chapter.summary}, ${chapter.body}, 'Handbook update')`;
	}
}

export async function seedProjects(db: Sql) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM projects`;
	if (count > 0) return;

	const members = await db`SELECT id, name FROM members ORDER BY id`;
	const findMember = (raw: string): number | null => {
		const lower = raw.trim().toLowerCase();
		if (!lower) return null;
		const exact = members.find((m) => (m.name as string).toLowerCase() === lower);
		if (exact) return exact.id as number;
		const first = lower.split(/\s+/)[0];
		const partial = members.find((m) => (m.name as string).toLowerCase().split(/\s+/)[0] === first);
		return partial ? (partial.id as number) : null;
	};

	const maxKanNum = Math.max(59, ...KAN_SEED_ISSUES.map((r) => r.number));
	const trianId = findMember(KAN_PROJECT_SEED.leadName);
	const [kan] = await db`
		INSERT INTO projects (key, name, description, icon, color, status, lead_id, due_date, next_issue_number, position)
		VALUES (
			${KAN_PROJECT_SEED.key},
			${KAN_PROJECT_SEED.name},
			${KAN_PROJECT_SEED.description},
			${KAN_PROJECT_SEED.icon},
			${KAN_PROJECT_SEED.color},
			${KAN_PROJECT_SEED.status},
			${trianId},
			${KAN_PROJECT_SEED.dueDate},
			${maxKanNum + 1},
			0
		)
		RETURNING id`;

	for (const m of members) {
		await db`
			INSERT INTO project_members (project_id, member_id, role)
			VALUES (${kan.id}, ${m.id}, ${m.id === trianId ? 'lead' : 'member'})
			ON CONFLICT DO NOTHING`;
	}

	for (const [idx, ms] of KAN_PROJECT_SEED.milestones.entries()) {
		await db`
			INSERT INTO project_milestones (project_id, name, due_date, status, position)
			VALUES (${kan.id}, ${ms.name}, ${ms.dueDate}, ${ms.status}, ${idx})`;
	}

	const keyToId = new Map<string, number>();
	for (const [idx, row] of KAN_SEED_ISSUES.entries()) {
		const [inserted] = await db`
			INSERT INTO issues (
				project_id, number, key, type, title, description, status, priority,
				assignee_id, reporter_id, due_date, labels, position
			)
			VALUES (
				${kan.id},
				${row.number},
				${row.key},
				${row.type},
				${row.title},
				${row.description},
				${row.status},
				${row.priority},
				${findMember(row.assigneeName)},
				${findMember(row.reporterName) ?? trianId},
				${row.dueDate},
				${row.labels},
				${idx}
			)
			RETURNING id`;
		keyToId.set(row.key, inserted.id as number);
	}

	for (const row of KAN_SEED_ISSUES) {
		if (!row.parentKey) continue;
		const id = keyToId.get(row.key);
		const parentId = keyToId.get(row.parentKey);
		if (id && parentId) {
			await db`UPDATE issues SET parent_id = ${parentId} WHERE id = ${id}`;
		}
	}

	const kan38Id = keyToId.get('KAN-38') ?? null;
	await db`
		INSERT INTO project_files (project_id, issue_id, title, url, file_kind, added_by)
		VALUES (
			${kan.id},
			${kan38Id},
			'Cost And Plan Strategy Breakdown',
			'https://nomi-build.atlassian.net/wiki/spaces/PM/pages/229635/Cost+And+Plan+Strategy+Breakdown',
			'wiki',
			${trianId}
		)`;

	await db`
		INSERT INTO saved_views (project_id, name, view_type, filters, group_by, sort_by, created_by, is_shared)
		VALUES
			(${kan.id}, 'PD Tasks', 'list', ${db.json({ label: ['PD'] })}, 'epic', 'key', ${trianId}, true),
			(${kan.id}, 'SWE Tasks', 'list', ${db.json({ label: ['SWE'] })}, 'epic', 'key', ${trianId}, true)`;

	const marioId = findMember(GTM_PROJECT_SEED.leadName);
	const legacyItems = await db`SELECT * FROM items ORDER BY position, id`;
	const [gtm] = await db`
		INSERT INTO projects (key, name, description, icon, color, status, lead_id, due_date, next_issue_number, position)
		VALUES (
			${GTM_PROJECT_SEED.key},
			${GTM_PROJECT_SEED.name},
			${GTM_PROJECT_SEED.description},
			${GTM_PROJECT_SEED.icon},
			${GTM_PROJECT_SEED.color},
			${GTM_PROJECT_SEED.status},
			${marioId},
			${GTM_PROJECT_SEED.dueDate},
			${legacyItems.length + 1},
			1
		)
		RETURNING id`;

	for (const m of members) {
		await db`
			INSERT INTO project_members (project_id, member_id, role)
			VALUES (${gtm.id}, ${m.id}, ${m.id === marioId ? 'lead' : 'member'})
			ON CONFLICT DO NOTHING`;
	}

	for (const [idx, ms] of GTM_PROJECT_SEED.milestones.entries()) {
		await db`
			INSERT INTO project_milestones (project_id, name, due_date, status, position)
			VALUES (${gtm.id}, ${ms.name}, ${ms.dueDate}, ${ms.status}, ${idx})`;
	}

	const areaLabel: Record<string, string[]> = {
		launch: ['GTM'],
		content: ['GTM'],
		tools: ['Ops'],
		ops: ['Ops'],
	};
	const mapLegacyStatus = (s: string) => (s === 'doing' ? 'in_progress' : s === 'blocked' ? 'blocked' : s === 'done' ? 'done' : 'todo');

	for (const [idx, it] of legacyItems.entries()) {
		const num = idx + 1;
		await db`
			INSERT INTO issues (
				project_id, number, key, type, title, description, status, priority,
				assignee_id, reporter_id, due_date, labels, position
			)
			VALUES (
				${gtm.id},
				${num},
				${`GTM-${num}`},
				'task',
				${it.title},
				${it.notes ?? ''},
				${mapLegacyStatus(it.status as string)},
				${it.area === 'launch' ? 'high' : 'medium'},
				${findMember((it.owner as string) ?? '')},
				${marioId},
				${it.due ?? null},
				${areaLabel[it.area as string] ?? ['GTM']},
				${idx}
			)`;
	}
}

export async function seedTeams(db: Sql) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM teams`;
	if (count > 0) return;

	const members = await db`SELECT id, name FROM members ORDER BY id`;
	const memberId = (name: string) => members.find((m) => (m.name as string).toLowerCase() === name.toLowerCase())?.id as number | undefined;

	const defaults: { slug: string; name: string; description: string; icon: string; seedMembers: string[]; projectKey?: string }[] = [
		{ slug: 'design', name: 'Design', description: 'UI/UX design system, Sora visual craft, and studio experience.', icon: 'palette', seedMembers: ['Mario'] },
		{ slug: 'engineering', name: 'Engineering', description: 'Rust backend, SvelteKit web app, KMP native, and infrastructure.', icon: 'code', seedMembers: ['Trian'], projectKey: 'KAN' },
		{ slug: 'marketing', name: 'Marketing', description: 'Pre-launch waitlist, founder social cadence, and community growth.', icon: 'megaphone', seedMembers: ['Mario'], projectKey: 'GTM' },
		{ slug: 'product', name: 'Product', description: 'Roadmap prioritization, PRDs, pricing, and Go Live readiness.', icon: 'target', seedMembers: ['Mario', 'Trian'] },
	];

	for (const [idx, t] of defaults.entries()) {
		const [row] = await db`
			INSERT INTO teams (slug, name, description, icon, position)
			VALUES (${t.slug}, ${t.name}, ${t.description}, ${t.icon}, ${idx})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id`;
		if (!row) continue;
		for (const nm of t.seedMembers) {
			const mid = memberId(nm);
			if (mid) {
				await db`INSERT INTO team_members (team_id, member_id) VALUES (${row.id}, ${mid}) ON CONFLICT DO NOTHING`;
			}
		}
		if (t.projectKey) {
			await db`UPDATE projects SET team_id = ${row.id} WHERE key = ${t.projectKey} AND team_id IS NULL`;
		}
	}
}

export async function seedChat(db: Sql) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM chat_channels`;
	if (count > 0) return;

	const members = await db`SELECT id, name FROM members WHERE active = true ORDER BY id`;
	const memberIds = members.map((m) => m.id as number);
	const marioId = (members.find((m) => (m.name as string).toLowerCase() === 'mario')?.id as number | undefined) ?? memberIds[0] ?? null;
	const trianId = (members.find((m) => (m.name as string).toLowerCase() === 'trian')?.id as number | undefined) ?? marioId;

	const enrollAll = async (channelId: number) => {
		for (const mid of memberIds) {
			await db`
				INSERT INTO chat_channel_members (channel_id, member_id, role)
				VALUES (${channelId}, ${mid}, ${mid === marioId ? 'owner' : 'member'})
				ON CONFLICT DO NOTHING`;
		}
	};

	const baseChannels: { slug: string; name: string; topic: string; description: string; isDefault: boolean }[] = [
		{ slug: 'general', name: 'general', topic: 'Company-wide announcements, decisions, and daily sync', description: 'Main Nomi team channel replacing scattered WhatsApp groups.', isDefault: true },
		{ slug: 'ship-log', name: 'ship-log', topic: 'PRs merged, staging previews, and production releases', description: 'Everything shipped across backend, web, native, and portal.', isDefault: true },
		{ slug: 'random', name: 'random', topic: 'Watercooler, wins, memes, and inspiration', description: 'Non-work banter and cool finds.', isDefault: true },
	];

	const createdIds: Record<string, number> = {};
	for (const ch of baseChannels) {
		const [row] = await db`
			INSERT INTO chat_channels (slug, name, topic, description, kind, is_default, created_by)
			VALUES (${ch.slug}, ${ch.name}, ${ch.topic}, ${ch.description}, 'public', ${ch.isDefault}, ${marioId})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id`;
		if (row) {
			createdIds[ch.slug] = row.id as number;
			await enrollAll(row.id as number);
		}
	}

	const projects = await db`SELECT id, key, name, description FROM projects WHERE archived = false ORDER BY position, id`;
	for (const p of projects) {
		const slug = `${(p.key as string).toLowerCase()}-${(p.name as string).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')}`.slice(0, 48);
		const [row] = await db`
			INSERT INTO chat_channels (slug, name, topic, description, kind, project_id, is_default, created_by)
			VALUES (${slug}, ${slug}, ${`Project channel for ${p.key} · ${p.name}`}, ${(p.description as string) || ''}, 'public', ${p.id}, true, ${marioId})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id`;
		if (row) {
			createdIds[p.key as string] = row.id as number;
			await enrollAll(row.id as number);
		}
	}

	const teams = await db`SELECT id, slug, name, description FROM teams ORDER BY position, id`;
	for (const t of teams) {
		const slug = `team-${t.slug as string}`.slice(0, 48);
		const name = (t.slug as string).slice(0, 48);
		const [row] = await db`
			INSERT INTO chat_channels (slug, name, topic, description, kind, team_id, is_default, created_by)
			VALUES (${slug}, ${name}, ${(t.description as string) || `${t.name} team discussions`}, ${(t.description as string) || ''}, 'public', ${t.id}, true, ${marioId})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id`;
		if (row) {
			createdIds[slug] = row.id as number;
			await enrollAll(row.id as number);
		}
	}

	if (createdIds.general && marioId) {
		await db`
			INSERT INTO chat_messages (channel_id, author_id, body, metadata, pinned_at, pinned_by)
			VALUES (
				${createdIds.general},
				${marioId},
				${'Welcome to **Nomi Chat**! All project discussions, design reviews, and launch decisions now live right next to our tasks.\n\n- Mention any issue key like `KAN-44` or `GTM-1` to get a live clickable chip.\n- Paste screenshots (`⌘V`) for automatic WhatsApp-style compressed uploads, or attach Google Drive docs.\n- Hover any message to reply in a thread or turn it straight into a tracked issue.'},
				${db.json({ issueKeys: ['KAN-44', 'GTM-1'] })},
				now(),
				${marioId}
			)`;
	}

	if (createdIds.KAN && trianId) {
		await db`
			INSERT INTO chat_messages (channel_id, author_id, body, metadata)
			VALUES (
				${createdIds.KAN},
				${trianId},
				${'Project channel for **KAN · Nomi Build** is live. Drop updates for KAN-13 and KAN-44 here or check the **Issues** tab above to triage.'},
				${db.json({ issueKeys: ['KAN-13', 'KAN-44'] })}
			)`;
	}
}
