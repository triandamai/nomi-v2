import type postgres from 'postgres';
import type { Settings } from '$lib/domain/types';
import { WIKI_SEED_CHAPTERS } from '$lib/domain/wiki-seed';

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

export async function seedWiki(db: Sql) {
	const [{ count }] = await db`SELECT count(*)::int AS count FROM wiki_pages`;
	if (count > 0) return;

	for (const chapter of WIKI_SEED_CHAPTERS) {
		const [page] = await db`
			INSERT INTO wiki_pages (slug, space, audience, title, summary, body, brain_tab, position)
			VALUES (${chapter.slug}, ${chapter.space}, ${chapter.audience}, ${chapter.title}, ${chapter.summary}, ${chapter.body}, ${chapter.brainTab}, ${chapter.position})
			ON CONFLICT (slug) DO NOTHING
			RETURNING id, title, summary, body`;
		if (page) {
			await db`
				INSERT INTO wiki_revisions (page_id, title, summary, body, note)
				VALUES (${page.id}, ${page.title}, ${page.summary}, ${page.body}, 'Initial verified handbook')`;
		}
	}
}
