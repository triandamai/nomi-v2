import { apiUrl } from '$lib/server/api';
import { getPlatformStatus } from '$lib/server/platform';
import type { PageServerLoad } from './$types';

const TOKEN = /^[0-9a-f]{64}$/;

export type VerifyOutcome = 'verified' | 'invalid' | 'failed';

export const load: PageServerLoad = async ({ fetch, params }) => {
	const status = await getPlatformStatus(fetch);
	if (!TOKEN.test(params.token)) {
		return { outcome: 'invalid' as VerifyOutcome, email: '', alreadyVerified: false, status };
	}
	const response = await fetch(apiUrl('/api/waitlist/verify'), {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ token: params.token }),
	}).catch(() => null);
	if (!response) {
		return { outcome: 'failed' as VerifyOutcome, email: '', alreadyVerified: false, status };
	}
	if (response.ok) {
		const body = (await response.json().catch(() => ({}))) as { email?: string; already_verified?: boolean };
		return {
			outcome: 'verified' as VerifyOutcome,
			email: typeof body.email === 'string' ? body.email : '',
			alreadyVerified: Boolean(body.already_verified),
			status,
		};
	}
	if (response.status === 404) {
		return { outcome: 'invalid' as VerifyOutcome, email: '', alreadyVerified: false, status };
	}
	return { outcome: 'failed' as VerifyOutcome, email: '', alreadyVerified: false, status };
};
