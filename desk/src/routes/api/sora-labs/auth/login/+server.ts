import { json } from '@sveltejs/kit';
import { createAgentToken } from '$lib/server/agent-auth';
import { body } from '$lib/server/api';
import { isAllowedEmail, normalizeEmail, verifyPassword } from '$lib/server/auth';
import { findAccount } from '$lib/server/repo';
import { clearFailures, emailDomain, recordFailure, tooManyAttempts } from '$lib/server/session';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, getClientAddress }) => {
	const payload = await body(request);
	const email = normalizeEmail(typeof payload.email === 'string' ? payload.email : '');
	const password = typeof payload.password === 'string' ? payload.password : '';
	const rawDevice = typeof payload.device_name === 'string' ? payload.device_name.trim() : '';
	const tokenName = (rawDevice || 'Sora Labs CLI').slice(0, 80);
	const domain = emailDomain();

	if (!isAllowedEmail(email, domain)) {
		return json({ ok: false, error: `Use your @${domain} address.` }, { status: 400 });
	}

	const ip = getClientAddress();
	if (tooManyAttempts(email, ip)) {
		return json({ ok: false, error: 'Too many tries. Wait 15 minutes and try again.' }, { status: 429 });
	}

	const found = await findAccount(email);
	if (!found) {
		recordFailure(email, ip);
		return json({ ok: false, error: "That email and password don't match." }, { status: 401 });
	}
	if (found.disabled) {
		recordFailure(email, ip);
		return json({ ok: false, error: 'This account is turned off. Ask an admin.' }, { status: 403 });
	}
	if (found.mustReset) {
		return json(
			{ ok: false, error: 'Sign in on the Portal web app first to set your personal password.' },
			{ status: 403 },
		);
	}

	const valid = await verifyPassword(password, found.hash);
	if (!valid) {
		recordFailure(email, ip);
		return json({ ok: false, error: "That email and password don't match." }, { status: 401 });
	}

	clearFailures(email);
	const { token, raw } = await createAgentToken(found.user.id, found.user.memberId, tokenName);

	return json({
		ok: true,
		token: raw,
		token_id: token.id,
		user: {
			id: found.user.id,
			email: found.user.email,
			name: found.user.name,
			role: found.user.role,
			memberId: found.user.memberId,
		},
	});
};
