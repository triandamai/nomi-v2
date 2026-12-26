import { createHash } from 'node:crypto';
import { describe, expect, it } from 'vitest';
import { qrCode, qrPath } from './qr';

const print = (text: string) => createHash('sha256').update(JSON.stringify(qrCode(text))).digest('hex').slice(0, 12);

describe('qrCode', () => {
	it('grows with the link, and says no to one that is too long', () => {
		expect(qrCode('https://a.id/')).toHaveLength(21);
		expect(qrCode(`https://${'a'.repeat(32)}.cobain.app/`)).toHaveLength(33);
		expect(qrCode('a'.repeat(106))).toHaveLength(41);
		expect(qrCode('a'.repeat(107))).toBeNull();
	});

	it('stays the code that a phone read back', () => {
		expect([print('https://a.id/'), print('https://0123456789abcdef0123456789abcdef.cobain.app/'), print('https://0123456789abcdef0123456789abcdef.cobain-nomi.example.app/menu')]).toEqual(['6fdab360bf14', '4bb09ca25f71', 'fa5fea75b894']);
	});

	it('draws each dark square once', () => {
		expect(qrPath([[true, false], [false, true]])).toBe('M0 0h1v1h-1zM1 1h1v1h-1z');
	});
});
