import { createHash, randomBytes, scrypt, timingSafeEqual } from 'node:crypto';
import { promisify } from 'node:util';

const derive = promisify<string, Buffer, number, Buffer>(scrypt);
const SALT_LENGTH = 16;
const KEY_LENGTH = 64;

export const NOBODYS_HASH = `${'00'.repeat(SALT_LENGTH)}:${'00'.repeat(KEY_LENGTH)}`;

export const newToken = () => randomBytes(32).toString('base64url');
export const hashToken = (token: string) => createHash('sha256').update(token).digest('hex');

export async function hashPassword(password: string): Promise<string> {
	const salt = randomBytes(SALT_LENGTH);
	return `${salt.toString('hex')}:${(await derive(password, salt, KEY_LENGTH)).toString('hex')}`;
}

export async function isPassword(password: string, stored: string): Promise<boolean> {
	const [salt, key] = stored.split(':').map((part) => Buffer.from(part, 'hex'));
	const given = await derive(password, salt, KEY_LENGTH);
	return key.length === given.length && timingSafeEqual(key, given);
}

export function sameSecret(given: string, expected: string): boolean {
	return timingSafeEqual(Buffer.from(hashToken(given)), Buffer.from(hashToken(expected)));
}
