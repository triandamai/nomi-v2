import { fmtDate, today } from '$lib/domain/dates';
import { publishChatEvent } from '../chat-events';
import { sql } from '../db';
import { callGateway, gatewayConfigured, GatewayError } from './gateway';
import { agentLoop, type Message } from './loop';
import { getPortalAiSettings } from './portal-ai';
import { SYSTEM_PROMPT } from './prompt';
import { deskTools } from './tools';

const CHAT_ADDENDUM = `
You are replying inside Nomi Portal Team Chat because a teammate mentioned @nomi.
- Be concise, direct, and scannable (Markdown bullets, bold key terms, exact issue keys like KAN-44 when relevant).
- You have full context of the recent channel or thread messages below.
- If asked to summarize a thread, output Decisions, Action Items, and Open Questions.
- If asked about Nomi's roadmap, architecture, Wiki, or projects, use your tools to check live data instead of guessing.
`;

export async function runNomiChatMention(opts: {
	channelId: number;
	channelName: string;
	channelTopic: string;
	parentId: number | null;
	triggerMessageId: number;
	actorMemberId: number;
	actorName: string;
	postReply: (body: string, parentId: number | null) => Promise<void>;
}): Promise<void> {
	const aiSettings = await getPortalAiSettings();
	if (!aiSettings.chatEnabled) return;

	const replyParentId = opts.parentId ?? opts.triggerMessageId;

	if (!gatewayConfigured()) {
		await opts.postReply(
			'Nomi AI is not connected to the LLM gateway yet. An admin can configure `NOMI_API_URL` + `NOMI_SUPPORT_KEY` and select a model in **Settings → Nomi AI Model**.',
			replyParentId,
		);
		return;
	}

	await publishChatEvent({ type: 'bot:thinking', channelId: opts.channelId, parentId: replyParentId, botName: 'Nomi', active: true });

	try {
		const db = sql();
		const [members, contextRows] = await Promise.all([
			db`SELECT id, name FROM members`,
			opts.parentId
				? db`
					SELECT id, author_id, bot_name, body, created_at
					FROM chat_messages
					WHERE channel_id = ${opts.channelId}
					  AND (id = ${opts.parentId} OR parent_id = ${opts.parentId})
					  AND deleted_at IS NULL
					ORDER BY id ASC
					LIMIT 40`
				: db`
					SELECT id, author_id, bot_name, body, created_at
					FROM chat_messages
					WHERE channel_id = ${opts.channelId}
					  AND parent_id IS NULL
					  AND deleted_at IS NULL
					ORDER BY id DESC
					LIMIT 25`,
		]);

		const nameById = new Map<number, string>(members.map((m) => [Number(m.id), String(m.name)]));
		const ordered = opts.parentId ? contextRows : [...contextRows].reverse();

		const transcript = ordered
			.map((r) => {
				const who = r.bot_name ? String(r.bot_name) : nameById.get(Number(r.author_id)) ?? 'Teammate';
				return `${who}: ${String(r.body ?? '').trim()}`;
			})
			.filter(Boolean)
			.join('\n');

		const tools = deskTools({
			memberId: opts.actorMemberId,
			actorName: opts.actorName,
			emit: () => {},
		});

		const day = fmtDate(today(), { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
		const userPrompt = [
			`(${day} · Channel: ${opts.channelName}${opts.channelTopic ? ` — ${opts.channelTopic}` : ''} · Called by ${opts.actorName})`,
			'',
			'Recent conversation:',
			transcript,
			'',
			`Respond directly to ${opts.actorName}'s latest @nomi request.`,
		].join('\n');

		const messages: Message[] = [{ role: 'user', content: [{ type: 'text', text: userPrompt }] }];

		const res = await agentLoop({
			call: (req) => callGateway({ ...req, admin_model_id: aiSettings.adminModelId ?? undefined }),
			system: `${SYSTEM_PROMPT}\n${CHAT_ADDENDUM}`,
			tools,
			messages,
			maxTurns: 10,
			maxTokens: 2500,
		});

		const text = res.reply?.trim() || 'Done.';
		await opts.postReply(text, replyParentId);
	} catch (e) {
		const msg = e instanceof GatewayError ? e.message : 'Nomi hit a snag answering that. Try again in a moment.';
		await opts.postReply(msg, replyParentId).catch(() => {});
	} finally {
		await publishChatEvent({ type: 'bot:thinking', channelId: opts.channelId, parentId: replyParentId, botName: 'Nomi', active: false });
	}
}
