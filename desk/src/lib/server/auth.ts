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
