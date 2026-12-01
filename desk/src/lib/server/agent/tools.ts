import { betaZodTool } from '@anthropic-ai/sdk/helpers/beta/zod';
import { z } from 'zod';
import { addDays, isDate, weekStart } from '$lib/domain/dates';
import { engagementRate, hasStats, postState, weekNeeds } from '$lib/domain/schedule';
import { PILLARS, PLATFORMS, type AgentStep, type Post } from '$lib/domain/types';
import { createIdea, createItem, createPost, loadWorkspace, log, updateItem, updatePost, type Workspace } from '../repo';
import { parseIdea, parseItem, parsePost } from '../validate';
import { hookFormulas, loadSkill, SKILL_NAMES } from './skills';
import { checkCaption, humanize } from './text';
import { DEFAULT_VOICE } from './prompt';

export type AgentContext = { memberId: number | null; actorName: string; emit: (step: AgentStep) => void };

const TBD = '@nomibuild post (topic TBD)';
const date = z.string().regex(/^\d{4}-\d{2}-\d{2}$/).describe('YYYY-MM-DD');

/** Every desk tool Nomi can use. Nothing here deletes, marks a post posted, or touches accounts or money. */
export function deskTools(ctx: AgentContext) {
	let ws: Workspace | null = null;
	const fresh = async () => (ws = await loadWorkspace());
	const current = async () => ws ?? fresh();
	const nameOf = (w: Workspace, id: number | null) => w.members.find((m) => m.id === id)?.name ?? null;
	const idOf = (w: Workspace, name: string | null | undefined) => (name ? (w.members.find((m) => m.name.toLowerCase() === name.trim().toLowerCase())?.id ?? undefined) : null);
	const brief = (w: Workspace, p: Post) => ({
		id: p.id, date: p.date, time: p.time, account: p.account === 'nomi' ? '@nomibuild' : 'personal', owner: nameOf(w, p.ownerId), platform: p.platform, format: p.format,
		pillar: p.pillar, status: postState(p, w.today), title: p.title === TBD ? '(topic not set yet: rotation slot)' : p.title, hasDriveFile: !!p.driveUrl, views: p.stats?.views ?? null,
	});
	const done = (tool: string, label: string, href: string | null = null) => ctx.emit({ tool, label, ok: true, href });
	const failed = (tool: string, label: string) => ctx.emit({ tool, label, ok: false });
	const by = `Nomi (for ${ctx.actorName})`;
	const json = (v: unknown) => JSON.stringify(v);

	return [
		betaZodTool({
			name: 'get_overview',
			description: 'The desk at a glance: today (Jakarta), the team and who is a founder, the @nomibuild slots and rotation order, weekly targets, what each founder still has to schedule this week and next, open plan items, and the team voice. Call this first.',
			inputSchema: z.object({}),
			run: async () => {
				const w = await fresh();
				const ws0 = weekStart(w.today);
				done('get_overview', 'Read the desk');
				return json({
					today: w.today, weekStarts: ws0,
					team: w.members.filter((m) => m.active).map((m) => ({ name: m.name, founder: m.isFounder })),
					nomibuildSlots: w.settings.slots, rotationOrder: w.settings.rotation.map((id) => nameOf(w, id)),
					targetsPerFounder: w.settings.targets,
					founderSchedule: w.members.filter((m) => m.isFounder && m.active).map((m) => ({ name: m.name, stillToScheduleThisWeek: weekNeeds(w.posts, m.id, ws0, w.settings.targets), nextWeek: weekNeeds(w.posts, m.id, addDays(ws0, 7), w.settings.targets) })),
					openPlanItems: w.items.filter((i) => i.status !== 'done').map((i) => ({ id: i.id, title: i.title, area: i.area, owner: i.owner, status: i.status, due: i.due })),
					openIdeas: w.ideas.filter((i) => i.status === 'open').length,
					voice: w.settings.voice || DEFAULT_VOICE,
					platforms: PLATFORMS, pillars: PILLARS,
				});
			},
		}),
		betaZodTool({
			name: 'list_posts',
			description: 'Posts on the calendar between two dates (default: today to 14 days ahead), optionally for one account or one person. Rotation slots without a topic show as "(topic not set yet)".',
			inputSchema: z.object({ from: date.optional(), to: date.optional(), account: z.enum(['nomi', 'personal']).optional(), person: z.string().optional().describe('Team member name') }),
			run: async ({ from, to, account, person }) => {
				const w = await current();
				const f = from ?? w.today, t = to ?? addDays(w.today, 14);
				const pid = person ? idOf(w, person) : null;
				const rows = w.posts.filter((p) => p.date && p.date >= f && p.date <= t && (!account || p.account === account) && (!person || p.ownerId === pid));
				done('list_posts', `Looked at ${rows.length} post${rows.length === 1 ? '' : 's'}, ${f} to ${t}`);
				return json(rows.map((p) => brief(w, p)));
			},
		}),
		betaZodTool({
			name: 'get_post',
			description: 'One post in full, including its caption or script and references.',
			inputSchema: z.object({ id: z.number().int() }),
			run: async ({ id }) => {
				const w = await current();
				const p = w.posts.find((x) => x.id === id);
				if (!p) return 'No post with that id.';
				return json({ ...brief(w, p), caption: p.caption, refs: p.refs, driveUrl: p.driveUrl, postUrl: p.postUrl, stats: p.stats });
			},
		}),
		betaZodTool({
			name: 'create_post',
			description: 'Put a new post on the calendar. Use status "draft" for an idea without a firm date and "scheduled" for a dated post. Put the full script or caption in `caption`. Never invent numbers; write {{your number}} where one is missing.',
			inputSchema: z.object({
				title: z.string().min(3).max(200), account: z.enum(['nomi', 'personal']), owner: z.string().describe('Team member name: whose account (personal) or who is responsible (@nomibuild)'),
				platform: z.enum(PLATFORMS), format: z.string().optional(), pillar: z.string().optional(), date: date, time: z.string().regex(/^\d{2}:\d{2}$/).optional(),
				status: z.enum(['draft', 'scheduled']).default('scheduled'), caption: z.string().max(5000).optional(), refs: z.array(z.string()).max(10).optional(), ideaId: z.number().int().optional(),
			}),
			run: async (a) => {
				// Writes check the live desk, not the snapshot from earlier in the run: teammates keep working meanwhile.
				const w = await fresh();
				const ownerId = idOf(w, a.owner);
				if (ownerId === undefined) return `There's no team member called ${a.owner}. Team: ${w.members.map((m) => m.name).join(', ')}.`;
				if (w.posts.some((p) => p.date === a.date && p.title.toLowerCase() === a.title.toLowerCase())) return 'A post with that title is already on that day. Update it instead.';
				const parsed = parsePost({ ...a, ownerId, format: a.format ?? '', pillar: PILLARS.includes(a.pillar ?? '') ? a.pillar : '' });
				if (!parsed.ok) {
					failed('create_post', `Couldn’t add “${a.title}”`);
					return 'Not saved: ' + json(parsed.errors);
				}
				const p = await createPost(parsed.value, ctx.memberId);
				await fresh();
				await log(ctx.memberId, `${by} scheduled “${p.title}”`, `/calendar?post=${p.id}`);
				done('create_post', `Added “${p.title}” · ${a.account === 'nomi' ? '@nomibuild' : a.owner} · ${a.date}${a.time ? ' ' + a.time : ''}`, `/calendar?post=${p.id}`);
				return json({ ok: true, id: p.id });
			},
		}),
		betaZodTool({
			name: 'update_post',
			description: 'Change a post that is not posted yet: give a rotation slot its topic, rewrite the script or caption, move the date, change owner or platform. Only the fields you pass change. Cannot mark a post as posted; people do that after posting.',
			inputSchema: z.object({
				id: z.number().int(), title: z.string().min(3).max(200).optional(), caption: z.string().max(5000).optional(), date: date.optional(), time: z.string().regex(/^\d{2}:\d{2}$/).optional(),
				owner: z.string().optional(), platform: z.enum(PLATFORMS).optional(), format: z.string().optional(), pillar: z.string().optional(), status: z.enum(['draft', 'scheduled']).optional(), refs: z.array(z.string()).max(10).optional(),
			}),
			run: async ({ id, owner, ...patch }) => {
				const w = await fresh();
				const p = w.posts.find((x) => x.id === id);
				if (!p) return 'No post with that id.';
				if (p.status === 'posted') return 'That post is already up. Posted content is left as it is.';
				const ownerId = owner === undefined ? p.ownerId : idOf(w, owner);
				if (ownerId === undefined) return `There's no team member called ${owner}.`;
				const merged = { ...p, ...Object.fromEntries(Object.entries(patch).filter(([, v]) => v !== undefined)), ownerId, pillar: patch.pillar !== undefined ? (PILLARS.includes(patch.pillar) ? patch.pillar : '') : p.pillar };
				const parsed = parsePost(merged as Record<string, unknown>);
				if (!parsed.ok) {
					failed('update_post', `Couldn’t update post ${id}`);
					return 'Not saved: ' + json(parsed.errors);
				}
				const u = await updatePost(id, { ...parsed.value, stats: p.stats });
				await fresh();
				await log(ctx.memberId, `${by} updated “${u!.title}”`, `/calendar?post=${id}`);
				done('update_post', `${p.title === TBD && patch.title ? 'Set the topic' : 'Updated'} “${u!.title}” · ${u!.date ?? ''}`, `/calendar?post=${id}`);
				return json({ ok: true });
			},
		}),
		betaZodTool({
			name: 'list_ideas',
			description: 'Ideas on the team board with their +1 count, newest first.',
			inputSchema: z.object({ status: z.enum(['open', 'planned', 'archived', 'all']).default('open') }),
			run: async ({ status }) => {
				const w = await current();
				const rows = w.ideas.filter((i) => status === 'all' || i.status === status);
				done('list_ideas', `Read ${rows.length} idea${rows.length === 1 ? '' : 's'}`);
				return json(rows.map((i) => ({ id: i.id, text: i.text, refs: i.refs, pillar: i.pillar, platform: i.platform, plusOnes: i.votes.length, by: nameOf(w, i.authorId) })));
			},
		}),
		betaZodTool({
			name: 'add_idea',
			description: 'Put an idea on the team board for people to +1. Use for ideas that are not ready to schedule.',
			inputSchema: z.object({ text: z.string().min(5).max(2000), refs: z.array(z.string()).max(10).optional(), pillar: z.string().optional(), platform: z.string().optional() }),
			run: async (a) => {
				const parsed = parseIdea(a);
				if (!parsed.ok) return 'Not saved: ' + json(parsed.errors);
				const i = await createIdea(parsed.value, ctx.memberId);
				await fresh();
				await log(ctx.memberId, `${by} added an idea: “${i.text.slice(0, 60)}”`, '/ideas');
				done('add_idea', `Added an idea: “${i.text.slice(0, 70)}”`, '/ideas');
				return json({ ok: true, id: i.id });
			},
		}),
		betaZodTool({
			name: 'add_plan_item',
			description: 'Add a task to the launch plan (areas: launch, content, tools, ops).',
			inputSchema: z.object({ title: z.string().min(3).max(200), area: z.enum(['launch', 'content', 'tools', 'ops']), owner: z.string().optional(), due: date.optional(), notes: z.string().max(2000).optional() }),
			run: async (a) => {
				const parsed = parseItem({ ...a, status: 'todo' });
				if (!parsed.ok) return 'Not saved: ' + json(parsed.errors);
				const i = await createItem(parsed.value);
				await fresh();
				await log(ctx.memberId, `${by} added “${i.title}” to the plan`, '/plan');
				done('add_plan_item', `Added “${i.title}” to the plan`, '/plan');
				return json({ ok: true, id: i.id });
			},
		}),
		betaZodTool({
			name: 'set_plan_item_status',
			description: 'Move a plan item to todo, doing, blocked or done. Only when the person asking says so.',
			inputSchema: z.object({ id: z.number().int(), status: z.enum(['todo', 'doing', 'blocked', 'done']) }),
			run: async ({ id, status }) => {
				const i = await updateItem(id, { status });
				if (!i) return 'No plan item with that id.';
				await fresh();
				await log(ctx.memberId, `${by} moved “${i.title}” to ${status}`, '/plan');
				done('set_plan_item_status', `Moved “${i.title}” to ${status}`, '/plan');
				return json({ ok: true });
			},
		}),
		betaZodTool({
			name: 'get_stats',
			description: 'How posted content did over the last N days: totals, by platform, by account, and the top posts with engagement rate.',
			inputSchema: z.object({ days: z.number().int().min(1).max(365).default(30) }),
			run: async ({ days }) => {
				const w = await current();
				const since = addDays(w.today, -(days - 1));
				const posted = w.posts.filter((p) => p.status === 'posted' && isDate(p.date) && p.date >= since);
				const s = posted.filter(hasStats);
				const sum = (f: (p: Post) => boolean) => s.filter(f).reduce((a, p) => a + (p.stats?.views ?? 0), 0);
				done('get_stats', `Read stats for the last ${days} days`);
				return json({
					published: posted.length, withStats: s.length, withoutStats: posted.length - s.length,
					viewsByPlatform: Object.fromEntries(PLATFORMS.map((pl) => [pl, sum((p) => p.platform === pl)])),
					top: [...s].sort((a, b) => (b.stats?.views ?? 0) - (a.stats?.views ?? 0)).slice(0, 5).map((p) => ({ ...brief(w, p), engagementRate: Math.round(engagementRate(p.stats) * 1000) / 10 })),
				});
			},
		}),
		betaZodTool({
			name: 'load_skill',
			description: `Load one of the Instagram skills before doing that kind of work. ig-plan: plan the week. ig-reel: a Reel script from an idea. ig-caption: the caption. ig-carousel: swipe posts. ig-story: story sequences. ig-repurpose: one piece into many. ig-human: de-slop any draft. ig-dm: outreach DMs. ig-comment: comments on others' posts. ig-audit: what worked.`,
			inputSchema: z.object({ name: z.enum(SKILL_NAMES) }),
			run: async ({ name }) => {
				done('load_skill', `Using ${name}`);
				return loadSkill(name);
			},
		}),
		betaZodTool({
			name: 'get_hook_formulas',
			description: 'The 26 Reel hook formulas from ig-reel: template, example, on-screen line, what each is for and how it gets ruined.',
			inputSchema: z.object({}),
			run: async () => hookFormulas(),
		}),
		betaZodTool({
			name: 'humanize_text',
			description: 'The ig-human cleaner: strips invisible characters, em dashes and stock AI words, and flags structures to rewrite by hand. Run every script, caption, comment or DM through it before saving.',
			inputSchema: z.object({ text: z.string().max(8000) }),
			run: async ({ text }) => {
				const r = humanize(text);
				done('humanize_text', r.changes.length || r.flags.length ? `Humanized a draft (${r.changes.length} fixes, ${r.flags.length} to rewrite)` : 'Checked a draft: clean');
				return json(r);
			},
		}),
		betaZodTool({
			name: 'check_caption',
			description: 'The ig-caption linter: the 125 characters the feed shows before "... more", length, hashtags (max 5), links, one ask, emoji, and search terms.',
			inputSchema: z.object({ caption: z.string().max(2500), keywords: z.array(z.string()).max(5).optional() }),
			run: async ({ caption, keywords }) => {
				const r = checkCaption(caption, keywords);
				done('check_caption', `Checked a caption: ${r.ready ? 'ready' : 'needs fixes'}`);
				return json(r);
			},
		}),
	];
}
