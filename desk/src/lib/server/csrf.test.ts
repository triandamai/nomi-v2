import { describe, expect, it } from 'vitest';
import { isCrossSiteForm } from './csrf';

const url = (p: string) => new URL(`https://portal.nomi.test${p}`);
const req = (method: string, type: string | null, origin: string | null) =>
	new Request('https://portal.nomi.test/x', { method, headers: { ...(type ? { 'content-type': type } : {}), ...(origin ? { origin } : {}) }, body: method === 'GET' ? undefined : 'a=1' });

describe('isCrossSiteForm', () => {
	it('blocks a form post from another site or with no origin', () => {
		expect(isCrossSiteForm(req('POST', 'application/x-www-form-urlencoded', 'https://evil.example'), url('/login'))).toBe(true);
		expect(isCrossSiteForm(req('POST', 'multipart/form-data; boundary=x', null), url('/settings'))).toBe(true);
	});
	it('allows same-site forms, JSON and reads', () => {
		expect(isCrossSiteForm(req('POST', 'application/x-www-form-urlencoded', 'https://portal.nomi.test'), url('/login'))).toBe(false);
		expect(isCrossSiteForm(req('POST', 'application/json', 'https://evil.example'), url('/api/x'))).toBe(false);
		expect(isCrossSiteForm(req('GET', null, null), url('/login'))).toBe(false);
	});
	it('lets Meet trade a code at the token endpoint server to server', () => {
		expect(isCrossSiteForm(req('POST', 'application/x-www-form-urlencoded', null), url('/oidc/token'))).toBe(false);
		expect(isCrossSiteForm(req('POST', 'application/x-www-form-urlencoded', null), url('/oidc/token/../login'))).toBe(true);
	});
});
