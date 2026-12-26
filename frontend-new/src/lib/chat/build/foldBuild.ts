import type { RenderedMessage } from '$lib/adapters/api';
import type { Reply, ThreadEntry } from '../thread';

type Block = { kind: string } & Record<string, unknown>;

const listed = (block: Block) => block.kind === 'todo_list' && Array.isArray(block.items) && block.items.length > 0;
const carriesItsOwnText = (block: Block) =>
	listed(block) || block.kind === 'build_ready' || block.kind === 'app_pictures' || (block.kind === 'questions' && block.blocking === false) || (block.kind === 'plan' && Boolean(block.parts));

export const isBuildCard = (message: RenderedMessage): boolean => ((message.content_blocks ?? []) as Block[]).some(carriesItsOwnText);

export const listsWork = (message: RenderedMessage): boolean => ((message.content_blocks ?? []) as Block[]).some(listed);

function join(before: Reply, entry: Reply): Reply {
	const steps = { reasoning: [...before.reasoning, ...entry.reasoning], activities: [...before.activities, ...entry.activities] };
	const followUps = entry.followUps.length ? entry.followUps : before.followUps;
	if (entry.thinkingOnly) return { ...before, ...steps };
	if (!entry.failure && isBuildCard(entry.message)) return { ...before, ...steps, followUps, message: entry.message, lead: [...before.lead, entry.message] };
	return { ...entry, ...steps, followUps, key: before.key, lead: before.lead };
}

export function foldBuild(entries: ThreadEntry[]): ThreadEntry[] {
	const out: ThreadEntry[] = [];
	for (const entry of entries) {
		const before = out.at(-1);
		if (entry.type !== 'reply') out.push(entry);
		else if (before?.type === 'reply' && before.bare && before.message.agent_display_name === entry.message.agent_display_name) out[out.length - 1] = join(before, entry);
		else if (!entry.failure && !entry.thinkingOnly && isBuildCard(entry.message)) out.push({ ...entry, bare: true, lead: [entry.message] });
		else out.push(entry);
	}
	return out;
}

function lastWord(entries: ThreadEntry[], index: number): Reply | undefined {
	const entry = entries[index];
	if (entry?.type !== 'reply' || !entry.bare) return entry?.type === 'reply' ? entry : undefined;
	return entries.slice(index + 1).find((one): one is Reply => one.type === 'reply' && !one.bare && one.message.agent_display_name === entry.message.agent_display_name);
}

export function buildTook(entries: ThreadEntry[], index: number): number {
	const entry = entries[index];
	if (entry?.type !== 'reply' || !entry.turnStart) return 0;
	return Date.parse((lastWord(entries, index) ?? entry).message.created_at) - Date.parse(entry.turnStart);
}

export function openList(entries: ThreadEntry[]): string | null {
	const index = entries.findLastIndex((entry) => entry.type === 'reply' && entry.lead.some(listsWork));
	const entry = entries[index];
	if (entry?.type !== 'reply' || lastWord(entries, index)) return null;
	return entry.lead.findLast(listsWork)?.id ?? null;
}
