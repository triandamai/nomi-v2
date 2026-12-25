import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { POST } = await import('./+server');

type Backend = { memory?: string; role?: string; refused?: boolean };

function answer(body: unknown, { memory = '', role = 'owner', refused = false }: Backend = {}) {
	const api = fakeBackend((call) => {
		const path = call.url.replace('http://api.test', '');
		if (path === '/api/onboarding/later') {
			const given = call.body as Record<string, string>;
			return refused ? json({ error: 'internal' }, 500) : json({ needed: false, step: 5, ask_later: false, answers: { role: given.role ?? null, business_type: given.business_type ?? null, heard_from: given.heard_from ?? null } });
		}
		if (path === '/api/memory/profile') return json({ text: memory });
		if (path === '/api/orgs') return json([{ id: 'org-1', name: 'Kopi Budi', role }]);
		if (path === '/api/me/plan') return json({ plan: { name: 'Gratis' }, builds: { left: 4 } });
		return json({}, 404);
	});
	const event = fakeEvent({ url: 'http://localhost/about-you', fetch: api.fetch, locals: { accessToken: 'a1' } });
	const request = new Request('http://localhost/about-you', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });
	return { api, sent: (path: string, method = 'PUT') => api.calls.filter((c) => c.url === `http://api.test${path}` && c.method === method).map((c) => c.body), run: () => POST({ ...event, request } as never) as Promise<Response> };
}

describe('telling us who you are, later', () => {
	it('keeps the answers, tells the crew, and says which plan they are on', async () => {
		const { sent, run } = answer({ role: 'business_owner', businessType: 'food_beverage', heardFrom: 'tiktok' });
		expect(await (await run()).json()).toEqual({ plan: { name: 'Gratis', left: 4 } });
		expect(sent('/api/onboarding/later', 'POST')).toEqual([{ role: 'business_owner', business_type: 'food_beverage', heard_from: 'tiktok' }]);
		expect(sent('/api/memory/profile')).toEqual([{ text: 'My role: Business owner\nIndustry: Food and drink' }]);
	});

	it('leaves the memory alone when the person wrote their own, or answered nothing', async () => {
		const own = answer({ role: 'freelancer' }, { memory: 'Saya jualan roti.' });
		await own.run();
		expect(own.sent('/api/memory/profile')).toEqual([]);
		const later = answer({ role: 'astronaut' });
		await later.run();
		expect(later.sent('/api/onboarding/later', 'POST')).toEqual([{}]);
		expect(later.sent('/api/memory/profile')).toEqual([]);
	});

	it('shows no plan to someone who works in another person’s workspace', async () => {
		expect(await (await answer({}, { role: 'member' }).run()).json()).toEqual({ plan: null });
	});

	it('says so when it could not be kept', async () => {
		expect((await answer({ role: 'freelancer' }, { refused: true }).run()).status).toBe(500);
	});
});
