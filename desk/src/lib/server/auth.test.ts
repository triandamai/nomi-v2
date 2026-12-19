import { describe, expect, it } from 'vitest';
import { afterEach } from 'vitest';
import { isAgentApiPath } from './agent-auth';
import { hashPassword, verifyPassword, isAllowedEmail, normalizeEmail, newToken, hashToken, passwordProblem, defaultPassword, matchesDefault, nameFromEmail } from './auth';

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

describe('the default first-sign-in password', () => {
	afterEach(() => delete process.env.DESK_DEFAULT_PASSWORD);

	it('is off unless DESK_DEFAULT_PASSWORD has 8+ characters', () => {
		expect(defaultPassword()).toBeNull();
		process.env.DESK_DEFAULT_PASSWORD = 'short';
		expect(defaultPassword()).toBeNull();
		expect(matchesDefault('short')).toBe(false);
		process.env.DESK_DEFAULT_PASSWORD = '12345678';
		expect(defaultPassword()).toBe('12345678');
	});
	it('matches only the exact value', () => {
		process.env.DESK_DEFAULT_PASSWORD = 'kopi-pagi-42';
		expect(matchesDefault('kopi-pagi-42')).toBe(true);
		expect(matchesDefault('kopi-pagi-4')).toBe(false);
		expect(matchesDefault('')).toBe(false);
	});
	it('can never become someone\'s own password', () => {
		process.env.DESK_DEFAULT_PASSWORD = 'kopi-pagi-4242';
		expect(passwordProblem('kopi-pagi-4242')).toMatch(/default/);
	});
	it('names a new account from its address', () => {
		expect(nameFromEmail('mario@nomi.build')).toBe('Mario');
		expect(nameFromEmail('trian.damai@nomi.build')).toBe('Trian');
	});
});

describe('isAgentApiPath', () => {
	it('matches /api/sora-labs/* routes and excludes /api/sora-labs/auth/login', () => {
		expect(isAgentApiPath('/api/sora-labs/health')).toBe(true);
		expect(isAgentApiPath('/api/sora-labs/deck')).toBe(true);
		expect(isAgentApiPath('/api/sora-labs/sync/references')).toBe(true);
		expect(isAgentApiPath('/api/sora-labs/auth/me')).toBe(true);
		expect(isAgentApiPath('/api/sora-labs/auth/logout')).toBe(true);
		expect(isAgentApiPath('/api/sora-labs/auth/login')).toBe(false);
		expect(isAgentApiPath('/api/sora-labs/auth/login/')).toBe(false);
		expect(isAgentApiPath('/api/mcp')).toBe(true);
		expect(isAgentApiPath('/api/agent-tasks/next')).toBe(true);
		expect(isAgentApiPath('/api/posts')).toBe(false);
	});
});
