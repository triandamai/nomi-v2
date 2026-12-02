import { createHash, randomBytes, scrypt as scryptCb, timingSafeEqual } from 'node:crypto';

const PARAMS = { N: 16384, r: 8, p: 1, maxmem: 64 * 1024 * 1024 };
function scrypt(pw: string, salt: Buffer, len: number): Promise<Buffer> {
	return new Promise((resolve, reject) => scryptCb(pw, salt, len, PARAMS, (err, key) => (err ? reject(err) : resolve(key))));
}

export const normalizeEmail = (e: string) => e.trim().toLowerCase();
export function isAllowedEmail(email: string, domain: string): boolean {
	const m = /^([a-z0-9._%+-]+)@([a-z0-9.-]+)$/.exec(normalizeEmail(email));
	return !!m && m[2] === domain.toLowerCase();
}
export function passwordProblem(pw: string): string | null {
	if (pw.length < 10) return 'Use at least 10 characters.';
	if (matchesDefault(pw)) return 'Choose your own password, not the default one.';
	if (pw.length > 200) return 'Use at most 200 characters.';
	return null;
}
export async function hashPassword(pw: string): Promise<string> {
	const salt = randomBytes(16);
	const key = await scrypt(pw, salt, 64);
	return ['scrypt', salt.toString('base64'), key.toString('base64')].join('$');
}
export async function verifyPassword(pw: string, stored: string): Promise<boolean> {
	const [kind, s, k] = stored.split('$');
	if (kind !== 'scrypt' || !s || !k) return false;
	const want = Buffer.from(k, 'base64');
	const got = await scrypt(pw, Buffer.from(s, 'base64'), want.length);
	return got.length === want.length && timingSafeEqual(got, want);
}
export const newToken = () => randomBytes(32).toString('base64url');
export const hashToken = (t: string) => createHash('sha256').update(t).digest('hex');

/**
 * The team's first-sign-in password (DESK_DEFAULT_PASSWORD, 8+ characters). Anyone on the team domain
 * without an account, or whose account an admin reset, signs in with it once and must then choose
 * their own. Off when unset.
 */
export function defaultPassword(): string | null {
	const pw = process.env.DESK_DEFAULT_PASSWORD ?? '';
	return pw.length >= 8 ? pw : null;
}
export function matchesDefault(given: string): boolean {
	const want = defaultPassword();
	if (!want) return false;
	const sha = (v: string) => createHash('sha256').update(v).digest();
	return timingSafeEqual(sha(given), sha(want)) && given.length === want.length;
}
/** "trian.damai@nomi.build" → "Trian". */
export function nameFromEmail(email: string): string {
	const first = normalizeEmail(email).split('@')[0].split(/[._+-]/)[0] || 'Teammate';
	return first.charAt(0).toUpperCase() + first.slice(1);
}
