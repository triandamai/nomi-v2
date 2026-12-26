import { afterEach, describe, expect, it, vi } from 'vitest';
import { editingApi } from './api';
import { NOT_MADE } from './editing.svelte';

const wish = { shows: 'Es kopi susu', like: '/images/kopi.jpg', change: false };
const waiting = { id: 'a', path: 'static/images/es-kopi-susu.jpg', state: 'waiting' };
const listed = (state: string) => ({ available: true, limit: 10, left: 9, pictures: [{ ...waiting, state }] });

function nomi(answers: { asked?: Response; states?: string[] }) {
	const states = answers.states ?? ['made'];
	const fetched = vi.fn(async (_: string, init?: RequestInit) => {
		if (init?.method === 'POST') return answers.asked ?? new Response(JSON.stringify(waiting), { status: 201 });
		return new Response(JSON.stringify(listed(states.length > 1 ? states.shift()! : states[0])));
	});
	vi.stubGlobal('fetch', fetched);
	const listeners = new Set<(id: string) => void>();
	const api = editingApi(
		() => 'p1',
		(listener) => {
			listeners.add(listener);
			return () => listeners.delete(listener);
		},
	);
	return { api, fetched, listeners, says: (id: string) => listeners.forEach((listener) => listener(id)) };
}

afterEach(() => {
	vi.unstubAllGlobals();
	vi.useRealTimers();
});

describe('a picture made for one place in the app', () => {
	it('waits until that picture is ready, and stops listening', async () => {
		const { api, fetched, listeners, says } = nomi({ states: ['waiting', 'made'] });
		const making = api.makePicture!(wish);
		await vi.waitFor(() => expect(fetched).toHaveBeenCalledTimes(2));
		says('someone-elses');
		expect(fetched).toHaveBeenCalledTimes(2);
		says('a');
		expect(await making).toEqual({ src: '/images/es-kopi-susu.jpg' });
		expect(fetched.mock.calls[0]).toEqual(['/projects/p1/pictures', expect.objectContaining({ method: 'POST', body: JSON.stringify(wish) })]);
		expect(listeners.size).toBe(0);
	});

	it('looks again after the connection was lost', async () => {
		const { api, fetched, says } = nomi({ states: ['waiting', 'made'] });
		const making = api.makePicture!(wish);
		await vi.waitFor(() => expect(fetched).toHaveBeenCalledTimes(2));
		says('');
		expect(await making).toEqual({ src: '/images/es-kopi-susu.jpg' });
	});

	it('says why there is no picture', async () => {
		expect(await nomi({ asked: new Response('{}', { status: 402 }) }).api.makePicture!(wish)).toEqual({ failed: 402 });
		expect(await nomi({ states: ['failed'] }).api.makePicture!(wish)).toEqual({ failed: NOT_MADE });
	});

	it('doesn’t wait forever', async () => {
		vi.useFakeTimers();
		const { api, listeners } = nomi({ states: ['waiting'] });
		const making = api.makePicture!(wish);
		await vi.advanceTimersByTimeAsync(5 * 60_000);
		expect(await making).toEqual({ failed: NOT_MADE });
		expect(listeners.size).toBe(0);
	});
});
