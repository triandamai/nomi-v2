import { createHash, createPrivateKey, createPublicKey, createSign, randomBytes, timingSafeEqual, type KeyObject } from 'node:crypto';
import { sql } from './db';

const CODE_TTL_S = 60;
const ACCESS_TTL_S = 3600;
const ID_TTL_S = 3600;

export class OidcError extends Error {
	constructor(
		public code: string,
		public description: string,
		public status = 400,
	) {
		super(description);
	}
}

export type OidcConfig = { clientId: string; clientSecret: string; redirectUris: string[]; key: KeyObject; kid: string };

let cached: { raw: string; config: OidcConfig } | null = null;

export function oidcConfig(): OidcConfig | null {
	const clientId = process.env.DESK_OIDC_CLIENT_ID?.trim();
	const clientSecret = process.env.DESK_OIDC_CLIENT_SECRET?.trim();
	const pem = process.env.DESK_OIDC_PRIVATE_KEY?.replace(/\\n/g, '\n').trim();
	const redirectUris = (process.env.DESK_OIDC_REDIRECT_URIS ?? '')
		.split(',')
		.map((s) => s.trim())
		.filter(Boolean);
	if (!clientId || !clientSecret || !pem || !redirectUris.length) return null;
	const raw = [clientId, clientSecret, pem, redirectUris.join(',')].join('\u0000');
	if (cached?.raw === raw) return cached.config;
	const key = createPrivateKey(pem);
	const n = (createPublicKey(key).export({ format: 'jwk' }) as { n: string }).n;
	const kid = createHash('sha256').update(n).digest('base64url').slice(0, 16);
	cached = { raw, config: { clientId, clientSecret, redirectUris, key, kid } };
	return cached.config;
}

function requireConfig(): OidcConfig {
	const c = oidcConfig();
	if (!c) throw new OidcError('server_error', 'Sign-in for calls is not set up on this Portal.', 503);
	return c;
}

export const issuerFor = (origin: string) => (process.env.ORIGIN?.trim() || origin).replace(/\/$/, '');

export function discovery(issuer: string) {
	return {
		issuer,
		authorization_endpoint: `${issuer}/oidc/authorize`,
		token_endpoint: `${issuer}/oidc/token`,
		userinfo_endpoint: `${issuer}/oidc/userinfo`,
		jwks_uri: `${issuer}/oidc/jwks`,
		response_types_supported: ['code'],
		grant_types_supported: ['authorization_code'],
		subject_types_supported: ['public'],
		id_token_signing_alg_values_supported: ['RS256'],
		token_endpoint_auth_methods_supported: ['client_secret_basic', 'client_secret_post'],
		scopes_supported: ['openid', 'email', 'profile'],
		claims_supported: ['sub', 'email', 'email_verified', 'name', 'given_name', 'family_name'],
		code_challenge_methods_supported: ['S256', 'plain'],
	};
}

export function jwks() {
	const c = requireConfig();
	const jwk = createPublicKey(c.key).export({ format: 'jwk' });
	return { keys: [{ ...jwk, kid: c.kid, use: 'sig', alg: 'RS256' }] };
}

const b64 = (v: unknown) => Buffer.from(JSON.stringify(v)).toString('base64url');
const hash = (v: string) => createHash('sha256').update(v).digest('hex');
const now = () => Math.floor(Date.now() / 1000);

function signJwt(payload: Record<string, unknown>, c: OidcConfig): string {
	const head = `${b64({ alg: 'RS256', typ: 'JWT', kid: c.kid })}.${b64(payload)}`;
	return `${head}.${createSign('RSA-SHA256').update(head).sign(c.key).toString('base64url')}`;
}

function sameSecret(a: string, b: string): boolean {
	const x = createHash('sha256').update(a).digest();
	const y = createHash('sha256').update(b).digest();
	return timingSafeEqual(x, y);
}

type OidcUser = { id: number; email: string; name: string };

async function activeUser(id: number): Promise<OidcUser | null> {
	const [r] = await sql()`SELECT id, email, name FROM users WHERE id = ${id} AND NOT disabled`;
	return r ? { id: r.id, email: r.email, name: r.name } : null;
}

export function claimsFor(u: OidcUser) {
	const parts = u.name.trim().split(/\s+/);
	return {
		sub: `portal-${u.id}`,
		email: u.email,
		email_verified: true,
		name: u.name,
		given_name: parts[0] ?? u.name,
		family_name: parts.slice(1).join(' '),
	};
}

export type AuthorizeResult = { kind: 'redirect'; location: string } | { kind: 'login' } | { kind: 'error'; status: number; message: string };

export async function authorize(params: URLSearchParams, userId: number | null): Promise<AuthorizeResult> {
	const c = oidcConfig();
	if (!c) return { kind: 'error', status: 503, message: 'Sign-in for calls is not set up on this Portal.' };
	const clientId = params.get('client_id');
	const redirectUri = params.get('redirect_uri') ?? '';
	if (clientId !== c.clientId) return { kind: 'error', status: 400, message: 'Unknown application.' };
	if (!c.redirectUris.includes(redirectUri)) return { kind: 'error', status: 400, message: 'This return address is not allowed.' };

	const state = params.get('state');
	const back = (extra: Record<string, string>) => {
		const u = new URL(redirectUri);
		for (const [k, v] of Object.entries(extra)) u.searchParams.set(k, v);
		if (state) u.searchParams.set('state', state);
		return { kind: 'redirect' as const, location: u.toString() };
	};

	if (params.get('response_type') !== 'code') return back({ error: 'unsupported_response_type' });
	const scope = params.get('scope') ?? '';
	if (!scope.split(/\s+/).includes('openid')) return back({ error: 'invalid_scope' });
	const method = params.get('code_challenge_method') ?? 'plain';
	const challenge = params.get('code_challenge');
	if (challenge && method !== 'S256' && method !== 'plain') return back({ error: 'invalid_request', error_description: 'Unsupported code_challenge_method.' });

	if (!userId || !(await activeUser(userId))) {
		if ((params.get('prompt') ?? '').split(/\s+/).includes('none')) return back({ error: 'login_required' });
		return { kind: 'login' };
	}

	const code = randomBytes(32).toString('base64url');
	await sql()`
		INSERT INTO oidc_codes (code_hash, user_id, client_id, redirect_uri, nonce, code_challenge, scope, expires_at)
		VALUES (${hash(code)}, ${userId}, ${c.clientId}, ${redirectUri}, ${params.get('nonce')}, ${challenge ? `${method}:${challenge}` : null}, ${scope}, now() + make_interval(secs => ${CODE_TTL_S}))`;
	return back({ code });
}

export type TokenRequest = { form: URLSearchParams; authorization: string | null; issuer: string };

function clientCredentials(form: URLSearchParams, authorization: string | null): { id: string; secret: string } | null {
	if (authorization?.startsWith('Basic ')) {
		const raw = Buffer.from(authorization.slice(6), 'base64').toString('utf8');
		const i = raw.indexOf(':');
		if (i < 0) return null;
		return { id: decodeURIComponent(raw.slice(0, i).replace(/\+/g, ' ')), secret: decodeURIComponent(raw.slice(i + 1).replace(/\+/g, ' ')) };
	}
	const id = form.get('client_id');
	const secret = form.get('client_secret');
	return id && secret ? { id, secret } : null;
}

export async function exchangeCode({ form, authorization, issuer }: TokenRequest) {
	const c = requireConfig();
	const creds = clientCredentials(form, authorization);
	if (!creds || creds.id !== c.clientId || !sameSecret(creds.secret, c.clientSecret)) throw new OidcError('invalid_client', 'Client authentication failed.', 401);
	if (form.get('grant_type') !== 'authorization_code') throw new OidcError('unsupported_grant_type', 'Only authorization_code is supported.');
	const code = form.get('code');
	if (!code) throw new OidcError('invalid_request', 'code is required.');

	const [row] = await sql()`
		UPDATE oidc_codes SET used_at = now()
		WHERE code_hash = ${hash(code)} AND used_at IS NULL
		RETURNING user_id, client_id, redirect_uri, nonce, code_challenge, expires_at`;
	if (!row || row.client_id !== c.clientId || new Date(row.expires_at).getTime() < Date.now()) throw new OidcError('invalid_grant', 'The code is invalid or expired.');
	if (form.get('redirect_uri') !== row.redirect_uri) throw new OidcError('invalid_grant', 'redirect_uri does not match.');
	if (row.code_challenge) {
		const [method, challenge] = String(row.code_challenge).split(/:(.*)/s);
		const verifier = form.get('code_verifier') ?? '';
		const computed = method === 'S256' ? createHash('sha256').update(verifier).digest('base64url') : verifier;
		if (!verifier || computed !== challenge) throw new OidcError('invalid_grant', 'PKCE verification failed.');
	}

	const user = await activeUser(row.user_id);
	if (!user) throw new OidcError('invalid_grant', 'This account is turned off.');

	const accessToken = randomBytes(32).toString('base64url');
	await sql()`
		INSERT INTO oidc_access_tokens (token_hash, user_id, client_id, expires_at)
		VALUES (${hash(accessToken)}, ${user.id}, ${c.clientId}, now() + make_interval(secs => ${ACCESS_TTL_S}))`;
	await sql()`DELETE FROM oidc_codes WHERE expires_at < now() - interval '1 hour'`;
	await sql()`DELETE FROM oidc_access_tokens WHERE expires_at < now()`;

	const t = now();
	const idToken = signJwt({ iss: issuer, aud: c.clientId, iat: t, exp: t + ID_TTL_S, auth_time: t, ...(row.nonce ? { nonce: row.nonce } : {}), ...claimsFor(user) }, c);
	return { access_token: accessToken, token_type: 'Bearer', expires_in: ACCESS_TTL_S, id_token: idToken, scope: 'openid email profile' };
}

export async function userinfo(authorization: string | null) {
	const token = authorization?.startsWith('Bearer ') ? authorization.slice(7).trim() : '';
	if (!token) throw new OidcError('invalid_token', 'A bearer token is required.', 401);
	const [row] = await sql()`SELECT user_id FROM oidc_access_tokens WHERE token_hash = ${hash(token)} AND expires_at > now()`;
	const user = row ? await activeUser(row.user_id) : null;
	if (!user) throw new OidcError('invalid_token', 'The token is invalid or expired.', 401);
	return claimsFor(user);
}
