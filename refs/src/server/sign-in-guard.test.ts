import { describe, expect, it } from 'vitest';
import { safeNext, signInGuard } from './sign-in-guard';

describe('signInGuard', () => {
	it('blocks after five failures and opens again after 15 minutes', () => {
		let now = 0;
		const guard = signInGuard(() => now);
		for (let i = 0; i < 5; i++) {
			expect(guard.isBlocked('mario@nomi.build', '1.1.1.1')).toBe(false);
			guard.failed('mario@nomi.build', '1.1.1.1');
		}
		expect(guard.isBlocked('mario@nomi.build', '2.2.2.2')).toBe(true);
		expect(guard.isBlocked('trian@nomi.build', '1.1.1.1')).toBe(true);
		expect(guard.isBlocked('trian@nomi.build', '2.2.2.2')).toBe(false);
		now = 15 * 60_000;
		expect(guard.isBlocked('mario@nomi.build', '1.1.1.1')).toBe(false);
	});

	it('forgets an address after a good sign-in', () => {
		const guard = signInGuard(() => 0);
		for (let i = 0; i < 5; i++) guard.failed('mario@nomi.build');
		guard.succeeded('mario@nomi.build');
		expect(guard.isBlocked('mario@nomi.build')).toBe(false);
	});

	it('takes back one try that was not a wrong password', () => {
		const guard = signInGuard(() => 0);
		guard.undo('mario@nomi.build');
		for (let i = 0; i < 5; i++) guard.failed('mario@nomi.build');
		guard.undo('mario@nomi.build');
		expect(guard.isBlocked('mario@nomi.build')).toBe(false);
		guard.failed('mario@nomi.build');
		expect(guard.isBlocked('mario@nomi.build')).toBe(true);
	});
});

describe('safeNext', () => {
	it('follows only paths on this site', () => {
		expect(safeNext('/ref/0276?x=1')).toBe('/ref/0276?x=1');
		for (const next of [null, '', 'https://evil.test', '//evil.test', '/\\evil.test', '/\t/evil.test', '/.//evil.test', '/ref/..//evil.test', 'ref']) expect(safeNext(next)).toBe('/');
	});
});
