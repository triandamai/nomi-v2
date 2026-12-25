import type { QueuedAsk } from '$lib/projects/asks';

export type Waiting = 'next' | 'after' | 'taken';
export type WaitingMessages = Record<string, Waiting>;

export const closestPlace = (before: number | null, ahead: number | null): number | null => (ahead === null ? null : Math.min(before ?? Infinity, ahead + 1));

export function follow(before: WaitingMessages, { asks, ahead }: { asks: QueuedAsk[]; ahead: number | null }): WaitingMessages {
	const inLine = asks.filter((ask) => ask.message_id);
	const running = asks.some((ask) => ask.state === 'running');
	if (!running && (asks.length === 0 || ahead !== null)) return {};
	const now: WaitingMessages = {};
	for (const ask of inLine) if (ask.state !== 'running') now[ask.message_id!] = ask.when === 'after' ? 'after' : 'next';
	for (const [id, state] of Object.entries(before)) if (state !== 'after' && !inLine.some((ask) => ask.message_id === id)) now[id] = 'taken';
	return now;
}
