import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const playground = await import('./playground');

describe('the no-login demo on the server', () => {
	it('reads how much of the demo is left', async () => {
		const backend = fakeBackend(() => json({ open: true, full: false, used_tokens: 2_800_000, budget_tokens: 10_000_000, model: 'DeepSeek V4 Flash', keep_days: 7 }));
		expect(await playground.demoStatus(backend.fetch)).toEqual({ open: true, full: false, usedTokens: 2_800_000, budgetTokens: 10_000_000, model: 'DeepSeek V4 Flash', keepDays: 7 });
		expect(await playground.demoStatus(fakeBackend(() => 'unreachable').fetch)).toBeNull();
		expect(await playground.demoStatus(fakeBackend(() => json({}, 404)).fetch)).toEqual({ open: false, full: false, usedTokens: 0, budgetTokens: 0, model: null, keepDays: 0 });
	});

	it('starts a visit from the visitor’s own address and keeps them signed in', async () => {
		const backend = fakeBackend(() => json({ access_token: 'demo-access', refresh_token: 'demo-refresh' }, 201));
		const event = fakeEvent({ fetch: backend.fetch });
		expect(await playground.startVisit(event, '203.0.113.7', 'id')).toEqual({ ok: true });
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/playground/session', method: 'POST', body: { locale: 'id' } });
		expect(backend.calls[0].headers['x-forwarded-for']).toBe('203.0.113.7');
		expect(event.jar.get('access_token')).toBe('demo-access');
		expect(event.jar.get('refresh_token')).toBe('demo-refresh');
		expect(event.locals.accessToken).toBe('demo-access');
	});

	it('says why a visit could not start', async () => {
		for (const [status, error, problem] of [
			[503, 'playground_off', 'off'],
			[409, 'playground_full', 'full'],
			[429, 'rate_limited', 'rate_limited'],
			[500, 'failed', 'failed'],
		] as const) {
			const event = fakeEvent({ fetch: fakeBackend(() => json({ error }, status)).fetch });
			expect(await playground.startVisit(event, '203.0.113.7', 'en')).toEqual({ ok: false, problem });
			expect(event.jar.has('access_token')).toBe(false);
		}
		expect(await playground.startVisit(fakeEvent({ fetch: fakeBackend(() => 'unreachable').fetch }), '203.0.113.7', 'id')).toEqual({ ok: false, problem: 'failed' });
	});

	it('tells a demo visitor from someone with an account', async () => {
		const visitor = fakeBackend((call) => (call.url.endsWith('/api/platform/access') ? json({ playground: true }) : json({ projects: [{ id: 'p1' }] })));
		expect(await playground.whoIsHere(fakeEvent({ fetch: visitor.fetch, locals: { accessToken: 't' } }))).toEqual({ kind: 'visitor', projectId: 'p1' });
		const fresh = fakeBackend((call) => (call.url.endsWith('/api/platform/access') ? json({ playground: true }) : json({ projects: [] })));
		expect(await playground.whoIsHere(fakeEvent({ fetch: fresh.fetch, locals: { accessToken: 't' } }))).toEqual({ kind: 'visitor', projectId: null });
		const member = fakeBackend(() => json({ playground: false }));
		expect(await playground.whoIsHere(fakeEvent({ fetch: member.fetch, locals: { accessToken: 't' } }))).toEqual({ kind: 'member' });
		expect(await playground.whoIsHere(fakeEvent({}))).toEqual({ kind: 'none' });
	});

	it('reads the visitor’s own allowance', async () => {
		const backend = fakeBackend(() => json({ plan: { monthly_tokens: 300_000 }, tokens_used: 90_000 }));
		expect(await playground.demoUsage(fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' } }))).toEqual({ used: 90_000, allowance: 300_000 });
	});
});
