import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const onboarding = await import('./onboarding');

function eventWith(answer: Parameters<typeof fakeBackend>[0]) {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' } }) };
}

const row = {
	needed: true,
	step: 3,
	skipped: false,
	ask_later: true,
	answers: { role: 'business_owner', business_type: 'food_beverage', heard_from: null },
};

describe('loading onboarding', () => {
	it('reads the step and answers the backend keeps', async () => {
		const { backend, event } = eventWith(() => json(row));
		expect(await onboarding.loadOnboarding(event)).toEqual({
			needed: true,
			step: 3,
			askLater: true,
			answers: { role: 'business_owner', businessType: 'food_beverage', heardFrom: null },
		});
		expect(backend.calls[0].url).toBe('http://api.test/api/onboarding');
	});

	it('drops values it does not know and keeps the step in range', async () => {
		const { event } = eventWith(() => json({ needed: true, step: 9, answers: { role: 'astronaut', heard_from: 'tiktok' } }));
		const loaded = await onboarding.loadOnboarding(event);
		expect(loaded?.step).toBe(1);
		expect(loaded?.answers.role).toBeNull();
		expect(loaded?.answers.heardFrom).toBe('tiktok');
		expect(loaded?.askLater).toBe(false);
	});

	it('is null when the backend cannot say', async () => {
		expect(await onboarding.loadOnboarding(eventWith(() => json({ error: 'internal' }, 500)).event)).toBeNull();
		expect(await onboarding.loadOnboarding(eventWith(() => Promise.reject(new Error('down'))).event)).toBeNull();
	});
});

describe('saving onboarding', () => {
	it('keeps how far the person got', async () => {
		const { backend, event } = eventWith(() => json({ ...row, step: 2 }));
		const result = await onboarding.reachStep(event, 2);
		expect(result.ok && result.onboarding.step).toBe(2);
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/onboarding', method: 'PUT', body: { step: 2 } });
	});

	it('passes on the backend’s refusal code', async () => {
		const { event } = eventWith(() => json({ error: 'onboarding_completed' }, 409));
		expect(await onboarding.reachStep(event, 2)).toEqual({ ok: false, status: 409, code: 'onboarding_completed' });
	});

	it('sends only the answers given later, and nothing for "Nanti"', async () => {
		const { backend, event } = eventWith(() => json({ ...row, needed: false, ask_later: false }));
		await onboarding.answerLater(event, { role: 'freelancer', businessType: null, heardFrom: 'tiktok' });
		await onboarding.answerLater(event, { role: null, businessType: null, heardFrom: null });
		expect(backend.calls.map((call) => [call.url, call.method, call.body])).toEqual([
			['http://api.test/api/onboarding/later', 'POST', { role: 'freelancer', heard_from: 'tiktok' }],
			['http://api.test/api/onboarding/later', 'POST', {}],
		]);
	});
});
