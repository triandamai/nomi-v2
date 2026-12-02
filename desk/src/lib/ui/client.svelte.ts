import { invalidateAll } from '$app/navigation';
import type { Idea, Item, Post } from '$lib/domain/types';

/** What's open and what to say: one place for the whole app. */
export const ui = $state({
	peek: null as null | { post: Post | null; preset: Partial<Post> },
	idea: null as Idea | null,
	item: null as null | { item: Item | null },
	toast: '' as string,
	navOpen: false,
	agent: false,
});

let toastTimer: ReturnType<typeof setTimeout> | undefined;
export function toast(msg: string) {
	ui.toast = msg;
	clearTimeout(toastTimer);
	toastTimer = setTimeout(() => (ui.toast = ''), 2600);
}

export const openPost = (post: Post | null, preset: Partial<Post> = {}) => (ui.peek = { post, preset });

export class FieldErrors extends Error {
	constructor(public errors: Record<string, string>) {
		super('Check the highlighted fields.');
	}
}

/** Sends a change, refreshes everyone's view of the data, and says what happened. */
export async function api<T = unknown>(method: 'POST' | 'PUT' | 'PATCH' | 'DELETE', url: string, data?: unknown, done?: string): Promise<T> {
	let res: Response;
	try {
		res = await fetch(url, { method, headers: data === undefined ? {} : { 'content-type': 'application/json' }, body: data === undefined ? undefined : JSON.stringify(data) });
	} catch {
		toast('You seem to be offline. Nothing was saved.');
		throw new Error('offline');
	}
	if (res.status === 401) {
		location.href = '/login?next=' + encodeURIComponent(location.pathname);
		throw new Error('signed out');
	}
	const json = await res.json().catch(() => ({}));
	if (res.status === 422) throw new FieldErrors(json.errors ?? {});
	if (!res.ok) {
		toast(json.message ?? 'Couldn’t save. Try again.');
		throw new Error(json.message ?? 'failed');
	}
	await invalidateAll();
	if (done) toast(done);
	return json as T;
}
