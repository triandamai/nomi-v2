import { createHash, createPublicKey, createVerify, generateKeyPairSync } from 'node:crypto';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';
import { authorize, discovery, exchangeCode, jwks, OidcError, userinfo } from './oidc';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const REDIRECT = 'https://meet.nomi.test/api/v1.0/callback/';
const ISSUER = 'https://portal.nomi.test';

function params(extra: Record<string, string> = {}) {
	return new URLSearchParams({ client_id: 'meet', redirect_uri: REDIRECT, response_type: 'code', scope: 'openid email', state: 'st-1', nonce: 'n-1', ...extra });
}
function form(code: string, extra: Record<string, string> = {}) {
	return new URLSearchParams({ grant_type: 'authorization_code', code, redirect_uri: REDIRECT, client_id: 'meet', client_secret: 'meet-secret-123', ...extra });
}
async function codeFor(userId: number, extra: Record<string, string> = {}) {
	const r = await authorize(params(extra), userId);
	if (r.kind !== 'redirect') throw new Error('expected redirect');
	return new URL(r.location).searchParams.get('code')!;
}
function verifyJwt(token: string) {
	const [h, p, s] = token.split('.');
	const header = JSON.parse(Buffer.from(h, 'base64url').toString());
	const key = jwks().keys.find((k) => k.kid === header.kid)!;
	const ok = createVerify('RSA-SHA256').update(`${h}.${p}`).verify(createPublicKey({ key: key as never, format: 'jwk' }), Buffer.from(s, 'base64url'));
	return { ok, header, payload: JSON.parse(Buffer.from(p, 'base64url').toString()) };
}

describe.skipIf(!DB_URL)('oidc: the Portal as sign-in provider for Meet', () => {
	let prevUrl: string | undefined;
	let userId = 0;
	const env = { ...process.env };

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		prevUrl = process.env.DATABASE_URL;
		process.env.DATABASE_URL = DB_URL;
		const { privateKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
		process.env.DESK_OIDC_CLIENT_ID = 'meet';
		process.env.DESK_OIDC_CLIENT_SECRET = 'meet-secret-123';
		process.env.DESK_OIDC_REDIRECT_URIS = `${REDIRECT}, https://meet.nomi.test/other/`;
		process.env.DESK_OIDC_PRIVATE_KEY = privateKey.export({ type: 'pkcs8', format: 'pem' }).toString().replace(/\n/g, '\\n');
		await closeDb();
		await ensureReady();
		userId = (await sql()`INSERT INTO users (email, name, password_hash, role) VALUES ('budi.santoso@nomi.build', 'Budi Santoso', 'hash', 'member') RETURNING id`)[0].id;
	});

	afterAll(async () => {
		await closeDb();
		process.env = env;
		process.env.DATABASE_URL = prevUrl;
	});

	it('publishes discovery and a signing key', () => {
		const d = discovery(ISSUER);
		expect(d.authorization_endpoint).toBe(`${ISSUER}/oidc/authorize`);
		expect(jwks().keys[0]).toMatchObject({ kty: 'RSA', alg: 'RS256', use: 'sig' });
	});

	it('runs the code flow and signs an id_token Meet can verify', async () => {
		const r = await authorize(params(), userId);
		expect(r.kind).toBe('redirect');
		const back = new URL((r as { location: string }).location);
		expect(back.origin + back.pathname).toBe(REDIRECT);
		expect(back.searchParams.get('state')).toBe('st-1');
		const tokens = await exchangeCode({ form: form(back.searchParams.get('code')!), authorization: null, issuer: ISSUER });
		const { ok, payload } = verifyJwt(tokens.id_token);
		expect(ok).toBe(true);
		expect(payload).toMatchObject({ iss: ISSUER, aud: 'meet', nonce: 'n-1', sub: `portal-${userId}`, email: 'budi.santoso@nomi.build', name: 'Budi Santoso', given_name: 'Budi', family_name: 'Santoso' });
		expect(payload.exp).toBeGreaterThan(Date.now() / 1000);
		const info = await userinfo(`Bearer ${tokens.access_token}`);
		expect(info.email).toBe('budi.santoso@nomi.build');
	});

	it('accepts client_secret_basic', async () => {
		const code = await codeFor(userId);
		const f = form(code);
		f.delete('client_id');
		f.delete('client_secret');
		const basic = 'Basic ' + Buffer.from('meet:meet-secret-123').toString('base64');
		const tokens = await exchangeCode({ form: f, authorization: basic, issuer: ISSUER });
		expect(tokens.token_type).toBe('Bearer');
	});

	it('refuses a return address that is not registered, without redirecting', async () => {
		const r = await authorize(params({ redirect_uri: 'https://evil.example/cb' }), userId);
		expect(r).toMatchObject({ kind: 'error', status: 400 });
	});

	it('asks for sign-in when nobody is signed in, and answers login_required to a silent request', async () => {
		expect(await authorize(params(), null)).toEqual({ kind: 'login' });
		const silent = await authorize(params({ prompt: 'none' }), null);
		const back = new URL((silent as { location: string }).location);
		expect(back.searchParams.get('error')).toBe('login_required');
		expect(back.searchParams.get('code')).toBeNull();
	});

	it('lets a code work only once', async () => {
		const code = await codeFor(userId);
		await exchangeCode({ form: form(code), authorization: null, issuer: ISSUER });
		await expect(exchangeCode({ form: form(code), authorization: null, issuer: ISSUER })).rejects.toMatchObject({ code: 'invalid_grant' });
	});

	it('refuses an expired code, a wrong secret and a different return address', async () => {
		const expired = await codeFor(userId);
		await sql()`UPDATE oidc_codes SET expires_at = now() - interval '1 second' WHERE code_hash = ${createHash('sha256').update(expired).digest('hex')}`;
		await expect(exchangeCode({ form: form(expired), authorization: null, issuer: ISSUER })).rejects.toMatchObject({ code: 'invalid_grant' });
		const code = await codeFor(userId);
		await expect(exchangeCode({ form: form(code, { client_secret: 'nope' }), authorization: null, issuer: ISSUER })).rejects.toBeInstanceOf(OidcError);
		await expect(exchangeCode({ form: form(code, { redirect_uri: 'https://meet.nomi.test/other/' }), authorization: null, issuer: ISSUER })).rejects.toMatchObject({ code: 'invalid_grant' });
	});

	it('checks PKCE', async () => {
		const verifier = 'v'.repeat(64);
		const challenge = createHash('sha256').update(verifier).digest('base64url');
		const bad = await codeFor(userId, { code_challenge: challenge, code_challenge_method: 'S256' });
		await expect(exchangeCode({ form: form(bad, { code_verifier: 'w'.repeat(64) }), authorization: null, issuer: ISSUER })).rejects.toMatchObject({ code: 'invalid_grant' });
		const good = await codeFor(userId, { code_challenge: challenge, code_challenge_method: 'S256' });
		await expect(exchangeCode({ form: form(good, { code_verifier: verifier }), authorization: null, issuer: ISSUER })).resolves.toHaveProperty('id_token');
	});

	it('rejects userinfo without a valid token, and for a turned-off account', async () => {
		await expect(userinfo(null)).rejects.toMatchObject({ status: 401 });
		await expect(userinfo('Bearer nope')).rejects.toMatchObject({ status: 401 });
		const tokens = await exchangeCode({ form: form(await codeFor(userId)), authorization: null, issuer: ISSUER });
		await sql()`UPDATE users SET disabled = true WHERE id = ${userId}`;
		await expect(userinfo(`Bearer ${tokens.access_token}`)).rejects.toMatchObject({ status: 401 });
		await sql()`UPDATE users SET disabled = false WHERE id = ${userId}`;
	});
});
