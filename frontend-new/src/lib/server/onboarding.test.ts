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
	answers: { role: 'business_owner', business_type: 'food_beverage', team_size: '6_10', heard_from: null, heard_from_other: null },
};

describe('loading onboarding', () => {
	it('reads the step and answers the backend keeps', async () => {
		const { backend, event } = eventWith(() => json(row));
		expect(await onboarding.loadOnboarding(event)).toEqual({
			needed: true,
			step: 3,
			answers: { role: 'business_owner', businessType: 'food_beverage', teamSize: '6_10', heardFrom: null },
		});
		expect(backend.calls[0].url).toBe('http://api.test/api/onboarding');
	});

	it('drops values it does not know and keeps the step in range', async () => {
		const { event } = eventWith(() => json({ needed: true, step: 9, answers: { role: 'astronaut', team_size: '1_5' } }));
		const loaded = await onboarding.loadOnboarding(event);
		expect(loaded?.step).toBe(1);
		expect(loaded?.answers.role).toBeNull();
		expect(loaded?.answers.teamSize).toBe('1_5');
	});

	it('is null when the backend cannot say', async () => {
		expect(await onboarding.loadOnboarding(eventWith(() => json({ error: 'internal' }, 500)).event)).toBeNull();
		expect(await onboarding.loadOnboarding(eventWith(() => Promise.reject(new Error('down'))).event)).toBeNull();
	});
});

describe('saving onboarding', () => {
	it('puts the changes and returns the new state', async () => {
		const { backend, event } = eventWith(() => json({ ...row, step: 4 }));
		const result = await onboarding.saveOnboarding(event, { business_type: 'retail', team_size: '1_5', step: 4 });
		expect(result.ok && result.onboarding.step).toBe(4);
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/onboarding', method: 'PUT', body: { business_type: 'retail', team_size: '1_5', step: 4 } });
	});

	it('passes on the backend’s refusal code', async () => {
		const { event } = eventWith(() => json({ error: 'onboarding_completed' }, 409));
		expect(await onboarding.saveOnboarding(event, { step: 2 })).toEqual({ ok: false, status: 409, code: 'onboarding_completed' });
	});

	it('completes, saying whether it was skipped', async () => {
		const { backend, event } = eventWith(() => json({ ...row, needed: false, skipped: true }));
		const result = await onboarding.completeOnboarding(event, true);
		expect(result.ok && result.onboarding.needed).toBe(false);
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/onboarding/complete', method: 'POST', body: { skipped: true } });
	});
});
