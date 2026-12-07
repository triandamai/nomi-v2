import { describe, expect, it } from 'vitest';
import { hasBrainBearerToken, isBrainReadRequest } from './brain-auth';

describe('brain bearer token authentication', () => {
	const secret = 'nomi-brain-secret-token-2026';

	it('matches only read-only GET brain and wiki export routes', () => {
		expect(isBrainReadRequest('/api/brain/llms.txt', 'GET')).toBe(true);
		expect(isBrainReadRequest('/api/brain/llms-full.txt', 'GET')).toBe(true);
		expect(isBrainReadRequest('/api/brain/context.json', 'GET')).toBe(true);
		expect(isBrainReadRequest('/api/wiki', 'GET')).toBe(true);
		expect(isBrainReadRequest('/api/wiki/export.md', 'GET')).toBe(true);
		expect(isBrainReadRequest('/api/wiki', 'POST')).toBe(false);
		expect(isBrainReadRequest('/api/wiki/access', 'PATCH')).toBe(false);
		expect(isBrainReadRequest('/api/brain/llms.txt', 'POST')).toBe(false);
		expect(isBrainReadRequest('/api/posts', 'GET')).toBe(false);
		expect(isBrainReadRequest('/brain', 'GET')).toBe(false);
		expect(isBrainReadRequest('/wiki', 'GET')).toBe(false);
	});

	it('accepts valid bearer tokens and rejects missing, short, or wrong tokens', () => {
		const okReq = new Request('https://portal.nomi.build/api/brain/llms.txt', {
			headers: { authorization: `Bearer ${secret}` },
		});
		const wrongReq = new Request('https://portal.nomi.build/api/brain/llms.txt', {
			headers: { authorization: 'Bearer wrong-secret-token-2026' },
		});
		const noHeader = new Request('https://portal.nomi.build/api/brain/llms.txt');

		expect(hasBrainBearerToken(okReq, secret)).toBe(true);
		expect(hasBrainBearerToken(wrongReq, secret)).toBe(false);
		expect(hasBrainBearerToken(noHeader, secret)).toBe(false);
		expect(hasBrainBearerToken(okReq, 'too-short')).toBe(false);
		expect(hasBrainBearerToken(okReq, '')).toBe(false);
	});
});
