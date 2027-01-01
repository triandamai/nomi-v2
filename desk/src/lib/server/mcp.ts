import { renderLlmsFull } from '$lib/domain/brain';
import { learnIdFromParam, learnParam, learnTitle } from '$lib/domain/learn';
import { isSafeSlug } from '$lib/domain/sora-labs';
import { ISSUE_STATUSES } from '$lib/domain/types';
import { activeBoard, AgentTaskError, assignTask, completeTask, findTasks, linkPr, startTask, updateTask, type AgentCaller } from './agent-tasks';
import { ChatError, createMessage } from './chat-repo';
import { sql } from './db';
import { getLearnPage, listLearnPages } from './learn-repo';
import { loadWorkspace } from './repo';
import { getSoraReferenceDetail, searchSoraMoodboard } from './sora-labs-repo';
import { getWikiPage, listWikiPages } from './wiki-repo';

export const MCP_PROTOCOL_VERSIONS = ['2025-06-18', '2025-03-26', '2024-11-05'] as const;
const SERVER_INFO = { name: 'nomi-portal', title: 'Nomi Portal', version: '1.0.0' };

const INSTRUCTIONS = `Nomi Portal is the team's board. Track every non-trivial task on it:
1. Before writing code, call nomi_start_task with a short title (and the branch if one exists). Portal picks up the matching existing card itself; it creates one only when nothing matches. If it answers needsChoice, call again with the right issueKey, or createNew: true.
2. Use the branch it returns and put "Closes <KEY>" in the PR body.
3. Right after opening the PR, call nomi_link_pr. The card moves to Review; the GitHub webhook moves it to Done on merge.
4. For work with no PR, call nomi_complete_task when it is done.
5. To hand a card to a teammate, call nomi_assign_task with their name or email (status todo when nobody has started it).`;

type Json = Record<string, unknown>;
type RpcRequest = { jsonrpc?: string; id?: string | number | null; method?: string; params?: Json };
type RpcResponse = { jsonrpc: '2.0'; id: string | number | null; result?: unknown; error?: { code: number; message: string } };

const str = { type: 'string' } as const;
const STATUS_ENUM = { type: 'string', enum: [...ISSUE_STATUSES] } as const;
const agentNameProp = { agentName: { type: 'string', description: 'Your name as a coding agent, e.g. "Claude Code", "Antigravity", "Cursor", "Codex". Defaults to the token name.' } };

async function readLearn(slug: string | undefined) {
	if (!slug) return { pages: (await listLearnPages()).map((p) => ({ slug: learnParam(p), title: learnTitle(p), parentId: p.parentId })) };
	const id = learnIdFromParam(slug);
	const page = id ? await getLearnPage(id) : null;
	if (!page) throw new AgentTaskError(404, `No Learn page "${slug}". Call nomi_read_context with source "learn" and no slug to list them.`);
	return { slug: learnParam(page), title: learnTitle(page), body: page.body };
}

export const TOOLS = [
	{
		name: 'nomi_find_tasks',
		title: 'Find board cards',
		description: 'Search open cards on the Nomi Portal board (To Do and Idea first). Filter by text, project key, status, or only cards assigned to you.',
		inputSchema: {
			type: 'object',
			properties: {
				query: { ...str, description: 'Words from the title or description, or a card key like KAN-62.' },
				projectKey: { ...str, description: 'Project key, e.g. KAN or GTM.' },
				status: STATUS_ENUM,
				mineOnly: { type: 'boolean', description: 'Only cards assigned to the token owner.' },
				limit: { type: 'integer', minimum: 1, maximum: 50 },
			},
		},
		annotations: { readOnlyHint: true },
	},
	{
		name: 'nomi_start_task',
		title: 'Start a task',
		description:
			'Call before starting any non-trivial task. Picks up the existing card automatically (issueKey, a key in branch or title, or one clear title match on an open card), moves it to In Progress and assigns it to you. Creates a card only when nothing matches. If several cards could be this work it creates nothing and returns needsChoice with candidates: call again with issueKey, or createNew: true.',
		inputSchema: {
			type: 'object',
			properties: {
				title: { ...str, description: 'Short task title, e.g. "Retry button for failed checkout payments".' },
				description: str,
				issueKey: { ...str, description: 'Card to pick up, e.g. KAN-62. Skips matching.' },
				branch: { ...str, description: 'Current git branch, if any. A card key in it picks up that card.' },
				projectKey: { ...str, description: 'Project for matching and for a new card. Defaults to the board default (KAN).' },
				createNew: { type: 'boolean', description: 'Skip matching and create a new card.' },
				note: { ...str, description: 'One line on what you are doing now.' },
				...agentNameProp,
			},
			required: ['title'],
		},
	},
	{
		name: 'nomi_update_task',
		title: 'Update a task',
		description: 'Move a card (in_progress, review, blocked, done), set the one-line live note, or add a progress or blocker comment.',
		inputSchema: {
			type: 'object',
			properties: {
				issueKey: str,
				status: { type: 'string', enum: ['in_progress', 'review', 'blocked', 'done'] },
				note: { ...str, description: 'One line, shown live on the card.' },
				comment: { ...str, description: 'A comment on the card (markdown).' },
				...agentNameProp,
			},
			required: ['issueKey'],
		},
	},
	{
		name: 'nomi_assign_task',
		title: 'Assign a task',
		description:
			'Assign a card to a teammate by name or email ("me" for yourself), optionally moving it, e.g. back to todo when handing it off. A name that fits more than one teammate is refused with the matches; nothing changes.',
		inputSchema: {
			type: 'object',
			properties: {
				issueKey: str,
				assignee: { ...str, description: 'Teammate name, email, or the start of a name, e.g. "Brama", "neil@nomi.build", "me".' },
				status: STATUS_ENUM,
				note: { ...str, description: 'One line for the card. Defaults to "Assigned to <name>".' },
				...agentNameProp,
			},
			required: ['issueKey', 'assignee'],
		},
	},
	{
		name: 'nomi_link_pr',
		title: 'Link a pull request',
		description: 'Attach a GitHub PR to a card right after opening it. An open PR moves the card to Review; merged moves it to Done.',
		inputSchema: {
			type: 'object',
			properties: {
				issueKey: str,
				prUrl: { ...str, description: 'https://github.com/owner/repo/pull/123' },
				prNumber: { type: 'integer' },
				branch: str,
				prState: { type: 'string', enum: ['draft', 'open', 'merged'] },
				prTitle: str,
				...agentNameProp,
			},
			required: ['issueKey', 'prUrl'],
		},
	},
	{
		name: 'nomi_complete_task',
		title: 'Complete a task',
		description: 'Mark a card Done with a short summary. For work without a PR (design, research, GTM, ops).',
		inputSchema: { type: 'object', properties: { issueKey: str, summary: str, ...agentNameProp }, required: ['issueKey'] },
	},
	{
		name: 'nomi_read_context',
		title: 'Read team context',
		description: 'Read the live Nomi Source Brain (llms-full.txt), a Team Wiki page, or a Learn page (lessons, prompts, playbooks and guides for the team) by slug. Without a slug, source "wiki" or "learn" lists the pages.',
		inputSchema: { type: 'object', properties: { source: { type: 'string', enum: ['brain', 'wiki', 'learn'] }, slug: str }, required: ['source'] },
		annotations: { readOnlyHint: true },
	},
	{
		name: 'nomi_post_chat',
		title: 'Post to team chat',
		description: 'Post a short milestone, blocker or ship note to a Portal Chat channel, e.g. ship-log.',
		inputSchema: { type: 'object', properties: { channel: { ...str, description: 'Channel slug or name, e.g. ship-log.' }, body: str }, required: ['channel', 'body'] },
	},
	{
		name: 'sora_search_moodboard',
		title: 'Search Sora moodboard',
		description:
			'Search the online Sora Labs design reference moodboard with mood synonyms, OKLab palette matching, live Glicko-2 scores, and Style-Graph neighbors. Returns strong, good, related, and discovery picks with exact brand names, fonts, palette_5, and why_it_matches.',
		inputSchema: {
			type: 'object',
			properties: {
				prompt: { ...str, description: 'Design mood, product vertical, typography, or layout query.' },
				mode: { type: 'string', enum: ['dark', 'light'] },
				vertical: { ...str, description: 'Optional vertical filter, e.g. devtools, fintech, ai.' },
				target_color: { ...str, description: 'Optional target hex color for OKLab palette matching.' },
				similar_to: { ...str, description: 'Optional reference slug for Style-Graph neighbor traversal.' },
				limit: { type: 'integer', minimum: 1, maximum: 50 },
			},
			required: ['prompt'],
		},
		annotations: { readOnlyHint: true },
	},
	{
		name: 'sora_get_reference_extract',
		title: 'Get Sora reference extract',
		description:
			'Fetch a single Sora Labs reference brand_system extract (optionally sliced to specific modules) with source_url and hero_image_url.',
		inputSchema: {
			type: 'object',
			properties: {
				slug: { ...str, description: 'Reference slug from sora_search_moodboard.' },
				modules: {
					type: 'array',
					items: str,
					description: 'Optional module keys to include, e.g. ["profile", "colours", "typography", "surfaces", "interactions", "layout", "page_sections"].',
				},
			},
			required: ['slug'],
		},
		annotations: { readOnlyHint: true },
	},
] as const;

const RESOURCES = [
	{ uri: 'nomi://brain/llms-full.txt', name: 'Nomi Source Brain', mimeType: 'text/plain', description: 'Everything the team knows, in one file.' },
	{ uri: 'nomi://board/active', name: 'Active board', mimeType: 'application/json', description: 'In Progress and Review cards across the team.' },
];

class RpcError extends Error {
	constructor(
		public code: number,
		message: string,
	) {
		super(message);
	}
}

const s = (v: unknown) => (typeof v === 'string' ? v : undefined);
const b = (v: unknown) => (typeof v === 'boolean' ? v : undefined);
const n = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : undefined);
function need(args: Json, key: string): string {
	const v = s(args[key])?.trim();
	if (!v) throw new AgentTaskError(400, `${key} is required.`);
	return v;
}

async function brainText(origin: string) {
	const [ws, wikiPages] = await Promise.all([loadWorkspace(), listWikiPages()]);
	return renderLlmsFull({ origin, members: ws.members, items: ws.items, wikiPages });
}

async function callTool(name: string, args: Json, base: AgentCaller): Promise<unknown> {
	const caller = { ...base, agentName: s(args.agentName)?.trim().slice(0, 60) || base.agentName };
	switch (name) {
		case 'nomi_find_tasks':
			return {
				tasks: await findTasks(caller, {
					query: s(args.query),
					projectKey: s(args.projectKey),
					status: ISSUE_STATUSES.find((x) => x === args.status),
					mineOnly: b(args.mineOnly),
					limit: n(args.limit),
				}),
			};
		case 'nomi_start_task':
			return startTask(caller, {
				title: s(args.title) ?? '',
				description: s(args.description),
				issueKey: s(args.issueKey),
				branch: s(args.branch),
				projectKey: s(args.projectKey),
				createNew: b(args.createNew),
				note: s(args.note),
			});
		case 'nomi_update_task': {
			const status = (['in_progress', 'review', 'blocked', 'done'] as const).find((x) => x === args.status);
			if (args.status !== undefined && !status) throw new AgentTaskError(400, 'status must be in_progress, review, blocked or done.');
			return updateTask(caller, { issueKey: need(args, 'issueKey'), status, note: s(args.note), comment: s(args.comment) });
		}
		case 'nomi_assign_task': {
			const status = ISSUE_STATUSES.find((x) => x === args.status);
			if (args.status !== undefined && !status) throw new AgentTaskError(400, `status must be one of ${ISSUE_STATUSES.join(', ')}.`);
			return assignTask(caller, { issueKey: need(args, 'issueKey'), assignee: need(args, 'assignee'), status, note: s(args.note) });
		}
		case 'nomi_link_pr': {
			const prState = (['draft', 'open', 'merged'] as const).find((x) => x === args.prState);
			return linkPr(caller, {
				issueKey: need(args, 'issueKey'),
				prUrl: need(args, 'prUrl'),
				prNumber: n(args.prNumber),
				branch: s(args.branch),
				prState,
				prTitle: s(args.prTitle),
			});
		}
		case 'nomi_complete_task':
			return completeTask(caller, { issueKey: need(args, 'issueKey'), summary: s(args.summary) });
		case 'nomi_read_context': {
			if (args.source === 'brain') return { text: await brainText(caller.origin) };
			const slug = s(args.slug)?.trim();
			if (args.source === 'learn') return readLearn(slug);
			if (!slug) return { pages: (await listWikiPages()).map((p) => ({ slug: p.slug, title: p.title, summary: p.summary })) };
			const page = await getWikiPage(slug);
			if (!page) throw new AgentTaskError(404, `No wiki page "${slug}". Call nomi_read_context with source "wiki" and no slug to list them.`);
			return { slug: page.slug, title: page.title, body: page.body };
		}
		case 'nomi_post_chat': {
			const memberId = caller.user.memberId;
			if (!memberId) throw new AgentTaskError(403, 'This account has no team member profile to post as.');
			const ref = need(args, 'channel').replace(/^#/, '').toLowerCase();
			const [ch] = await sql()`
				SELECT id, slug FROM chat_channels
				WHERE (slug = ${ref} OR lower(name) = ${ref}) AND kind IN ('public', 'private') AND archived_at IS NULL
				LIMIT 1`;
			if (!ch) throw new AgentTaskError(404, `No channel "${ref}".`);
			const msg = await createMessage(ch.id, memberId, { body: need(args, 'body').slice(0, 4000) });
			return { posted: true, channel: ch.slug, messageId: msg.id };
		}
		case 'sora_search_moodboard': {
			const prompt = s(args.prompt)?.trim() ?? '';
			const mode = args.mode === 'dark' || args.mode === 'light' ? args.mode : undefined;
			const vertical = s(args.vertical)?.trim() || undefined;
			const targetColor = s(args.target_color)?.trim() || undefined;
			const similarTo = s(args.similar_to)?.trim() || undefined;
			const limit = n(args.limit);
			return searchSoraMoodboard({
				prompt,
				mode,
				vertical,
				targetColor,
				similarTo,
				limit,
			});
		}
		case 'sora_get_reference_extract': {
			const slug = need(args, 'slug').toLowerCase();
			if (!isSafeSlug(slug)) {
				throw new AgentTaskError(400, `Invalid reference slug "${slug}".`);
			}
			const modules = Array.isArray(args.modules)
				? args.modules.filter((m): m is string => typeof m === 'string' && m.trim().length > 0).map((m) => m.trim())
				: undefined;
			const detail = await getSoraReferenceDetail(slug, modules && modules.length > 0 ? { modules } : undefined);
			if (!detail) {
				throw new AgentTaskError(404, `Reference "${slug}" not found.`);
			}
			const meta = detail.metadata ?? {};
			return {
				slug: detail.slug,
				brand_name: typeof meta.brand_name === 'string' ? meta.brand_name : typeof meta.name === 'string' ? meta.name : detail.slug,
				title: typeof meta.title === 'string' ? meta.title : detail.slug,
				source_url: typeof meta.source_url === 'string' ? meta.source_url : '',
				hero_image_url: detail.hero_image_url,
				mode: typeof meta.mode === 'string' ? meta.mode : '',
				vertical: typeof meta.vertical === 'string' ? meta.vertical : '',
				is_golden: detail.is_golden,
				modules: modules ?? ['all'],
				brand_system: detail.brand_system,
			};
		}
		default:
			throw new RpcError(-32602, `Unknown tool: ${name}`);
	}
}

async function dispatch(req: RpcRequest, caller: AgentCaller): Promise<unknown> {
	const params = (req.params ?? {}) as Json;
	switch (req.method) {
		case 'initialize': {
			const asked = s(params.protocolVersion);
			const protocolVersion = MCP_PROTOCOL_VERSIONS.find((v) => v === asked) ?? MCP_PROTOCOL_VERSIONS[0];
			return { protocolVersion, capabilities: { tools: { listChanged: false }, resources: { listChanged: false } }, serverInfo: SERVER_INFO, instructions: INSTRUCTIONS };
		}
		case 'ping':
			return {};
		case 'tools/list':
			return { tools: TOOLS };
		case 'tools/call': {
			const name = s(params.name) ?? '';
			try {
				const result = await callTool(name, (params.arguments ?? {}) as Json, caller);
				return { content: [{ type: 'text', text: JSON.stringify(result, null, 2) }], structuredContent: result };
			} catch (e) {
				if (e instanceof RpcError) throw e;
				if (e instanceof AgentTaskError || e instanceof ChatError) {
					return { content: [{ type: 'text', text: e.message }], isError: true };
				}
				throw e;
			}
		}
		case 'resources/list':
			return { resources: RESOURCES };
		case 'resources/read': {
			const uri = s(params.uri);
			if (uri === 'nomi://brain/llms-full.txt') return { contents: [{ uri, mimeType: 'text/plain', text: await brainText(caller.origin) }] };
			if (uri === 'nomi://board/active') return { contents: [{ uri, mimeType: 'application/json', text: JSON.stringify({ tasks: await activeBoard(caller) }, null, 2) }] };
			throw new RpcError(-32002, `Resource not found: ${uri}`);
		}
		default:
			throw new RpcError(-32601, `Method not found: ${req.method}`);
	}
}

export async function handleMcpMessage(req: RpcRequest, caller: AgentCaller): Promise<RpcResponse | null> {
	const isNotification = req.id === undefined || req.id === null;
	if (req.jsonrpc !== '2.0' || typeof req.method !== 'string') {
		return isNotification ? null : { jsonrpc: '2.0', id: req.id ?? null, error: { code: -32600, message: 'Invalid Request' } };
	}
	if (isNotification) return null;
	try {
		return { jsonrpc: '2.0', id: req.id!, result: await dispatch(req, caller) };
	} catch (e) {
		if (e instanceof RpcError) return { jsonrpc: '2.0', id: req.id!, error: { code: e.code, message: e.message } };
		console.error('mcp', e);
		return { jsonrpc: '2.0', id: req.id!, error: { code: -32603, message: 'Internal error' } };
	}
}
