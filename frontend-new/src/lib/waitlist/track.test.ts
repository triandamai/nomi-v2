import { describe, expect, it, vi } from 'vitest';
import { campaignFrom, EVENTS_PATH, referrerHost, track, VISITOR_COOKIE, visitorId } from './track';

describe('page tracking', () => {
	it('keeps the campaign from the address, trimmed and cut short', () => {
		expect(campaignFrom(new URLSearchParams('utm_source=instagram&utm_medium=%20reel%20&utm_campaign=' + 'x'.repeat(200)))).toEqual({
			utm_source: 'instagram',
			utm_medium: 'reel',
			utm_campaign: 'x'.repeat(120),
		});
	});

	it('names only another site as the referrer', () => {
		expect(referrerHost('https://www.instagram.com/p/abc', 'nomi.build')).toBe('www.instagram.com');
		expect(referrerHost('https://nomi.build/manifesto', 'nomi.build')).toBe('');
		expect(referrerHost('', 'nomi.build')).toBe('');
	});

	it('gives a browser one random visitor id and keeps it', () => {
		const doc = { cookie: '' };
		expect(visitorId(doc, () => 'v-1')).toBe('v-1');
		expect(doc.cookie).toContain(`${VISITOR_COOKIE}=v-1`);
		const kept = { cookie: `other=1; ${VISITOR_COOKIE}=v-1` };
		expect(visitorId(kept, () => 'v-2')).toBe('v-1');
	});

	it('sends an event as JSON that outlives the page, without an address or an email', async () => {
		const send = vi.fn(async () => new Response(null, { status: 204 }));
		track('view', { url: new URL('https://nomi.build/waitlist?utm_source=tiktok'), referrer: 'https://www.tiktok.com/', doc: { cookie: `${VISITOR_COOKIE}=v-9` }, send });
		expect(send).toHaveBeenCalledOnce();
		const [path, init] = send.mock.calls[0] as unknown as [string, RequestInit];
		expect(path).toBe(EVENTS_PATH);
		expect(init).toMatchObject({ method: 'POST', keepalive: true, headers: { 'Content-Type': 'application/json' } });
		expect(JSON.parse(String(init.body))).toEqual({ kind: 'view', path: '/waitlist', referrer_host: 'www.tiktok.com', utm_source: 'tiktok', utm_medium: '', utm_campaign: '', visitor_id: 'v-9' });
	});
});
