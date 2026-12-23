import { createHash } from 'node:crypto';
import { personFromPortal, type Person } from './accounts';
import { newToken, sameSecret } from './secrets';

const ANSWER_WITHIN_MS = 10_000;

export const PORTAL_PROBLEMS = {
	failed: 'Couldn’t sign in with Portal. Try again.',
	address: 'Your Portal account needs a team address for this site.',
	off: 'This account is turned off. Ask an admin.',
};

export type Portal = { url: string; clientId: string; clientSecret: string };
export type PortalTrip = { state: string; verifier: string; next: string };
export type PortalAnswer = { person: Person } | { refused: keyof typeof PORTAL_PROBLEMS };

export function portalSettings(env: NodeJS.ProcessEnv): Portal | null {
	const { REFS_PORTAL_URL: url, REFS_PORTAL_CLIENT_ID: clientId, REFS_PORTAL_CLIENT_SECRET: clientSecret } = env;
	return url && clientId && clientSecret ? { url: url.replace(/\/+$/, ''), clientId, clientSecret } : null;
}

const backAddress = (site: string) => `${site}/login/portal/back`;

export function leaveForPortal({ url, clientId }: Portal, site: string, next: string): { address: string; trip: PortalTrip } {
	const trip = { state: newToken(), verifier: newToken(), next };
	const asked = new URLSearchParams({
		response_type: 'code',
		client_id: clientId,
		redirect_uri: backAddress(site),
		scope: 'openid email profile',
		state: trip.state,
		code_challenge: createHash('sha256').update(trip.verifier).digest('base64url'),
		code_challenge_method: 'S256',
	});
	return { address: `${url}/oidc/authorize?${asked}`, trip };
}

async function ask(address: string, request: RequestInit): Promise<Record<string, unknown>> {
	const answer = await fetch(address, { ...request, redirect: 'error', signal: AbortSignal.timeout(ANSWER_WITHIN_MS) });
	if (!answer.ok) throw new Error(`Portal answered ${answer.status}`);
	return answer.json();
}

async function whoCameBack({ url, clientId, clientSecret }: Portal, site: string, code: string, verifier: string) {
	const body = new URLSearchParams({ grant_type: 'authorization_code', code, redirect_uri: backAddress(site), client_id: clientId, client_secret: clientSecret, code_verifier: verifier });
	const { access_token: pass } = await ask(`${url}/oidc/token`, { method: 'POST', body });
	return ask(`${url}/oidc/userinfo`, { headers: { authorization: `Bearer ${pass}` } });
}

export async function returnFromPortal(portal: Portal, site: string, given: URLSearchParams, trip: PortalTrip | null): Promise<PortalAnswer> {
	const [code, state] = [given.get('code'), given.get('state')];
	if (!trip || given.has('error') || !code || !state || !sameSecret(state, trip.state)) return { refused: 'failed' };
	try {
		const { email, email_verified: isChecked, name } = await whoCameBack(portal, site, code, trip.verifier);
		if (typeof email !== 'string' || isChecked !== true) return { refused: 'address' };
		return await personFromPortal(email, typeof name === 'string' ? name : '');
	} catch (problem) {
		console.error('Portal sign-in failed:', problem);
		return { refused: 'failed' };
	}
}
