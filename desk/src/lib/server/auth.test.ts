import { describe, expect, it } from 'vitest';
import { hashPassword, verifyPassword, isAllowedEmail, normalizeEmail, newToken, hashToken, passwordProblem } from './auth';

describe('who may sign in', () => {
	it('accepts only the team domain, case-insensitively', () => {
		expect(isAllowedEmail('mario@nomi.build', 'nomi.build')).toBe(true);
		expect(isAllowedEmail(' Mario@Nomi.Build ', 'nomi.build')).toBe(true);
		expect(isAllowedEmail('mario@gmail.com', 'nomi.build')).toBe(false);
		expect(isAllowedEmail('mario@evil-nomi.build', 'nomi.build')).toBe(false);
		expect(isAllowedEmail('mario@nomi.build.evil.com', 'nomi.build')).toBe(false);
		expect(isAllowedEmail('@nomi.build', 'nomi.build')).toBe(false);
		expect(isAllowedEmail('a b@nomi.build', 'nomi.build')).toBe(false);
	});
	it('normalizes addresses', () => {
		expect(normalizeEmail('  Herry@NOMI.build ')).toBe('herry@nomi.build');
	});
});

describe('passwords', () => {
	it('verifies the right password and rejects others', async () => {
		const hash = await hashPassword('kopi susu 2026');
		expect(hash).not.toContain('kopi');
		expect(await verifyPassword('kopi susu 2026', hash)).toBe(true);
		expect(await verifyPassword('kopi susu 2027', hash)).toBe(false);
		expect(await verifyPassword('x', 'garbage')).toBe(false);
	});
	it('salts each hash', async () => {
		expect(await hashPassword('same one here')).not.toBe(await hashPassword('same one here'));
	});
	it('asks for at least 10 characters', () => {
		expect(passwordProblem('short')).toMatch(/10/);
		expect(passwordProblem('long enough pw')).toBeNull();
	});
});

describe('tokens', () => {
	it('are random and stored only as hashes', () => {
		const a = newToken(), b = newToken();
		expect(a).not.toBe(b);
		expect(a.length).toBeGreaterThanOrEqual(40);
		expect(hashToken(a)).toBe(hashToken(a));
		expect(hashToken(a)).not.toContain(a);
	});
});
