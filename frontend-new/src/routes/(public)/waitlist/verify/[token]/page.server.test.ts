import { describe, expect, it } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

const { load } = await import('./+page.server');

const validToken = 'a'.repeat(64);

const runLoad = (token: string, verifyAnswer: Response | 'unreachable') => {
	const backend = fakeBackend((call) => {
		if (call.url.endsWith('/api/waitlist/status')) {
			return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' });
		}
		return verifyAnswer;
	});
	const event = {
		...fakeEvent({ url: `http://localhost/waitlist/verify/${token}`, fetch: backend.fetch }),
		params: { token },
	};
	return { backend, result: load(event as never) };
};

describe('verifying a waitlist email', () => {
	it('confirms a valid token with the backend', async () => {
		const { backend, result } = runLoad(validToken, json({ email: 'sari@warungkopi.id', status: 'waiting', already_verified: false }));
		expect(await result).toMatchObject({ outcome: 'verified', email: 'sari@warungkopi.id', alreadyVerified: false });
		expect(backend.calls.some((call) => call.url.endsWith('/api/waitlist/verify'))).toBe(true);
	});

	it('marks malformed tokens invalid without calling the verify endpoint', async () => {
		const { backend, result } = runLoad('short-token', json({}, 200));
		expect(await result).toMatchObject({ outcome: 'invalid', email: '' });
		expect(backend.calls.some((call) => call.url.endsWith('/api/waitlist/verify'))).toBe(false);
	});

	it('handles unknown tokens and backend outages', async () => {
		expect(await runLoad(validToken, json({ error: 'invalid_token' }, 404)).result).toMatchObject({ outcome: 'invalid' });
		expect(await runLoad(validToken, 'unreachable').result).toMatchObject({ outcome: 'failed' });
	});
});
