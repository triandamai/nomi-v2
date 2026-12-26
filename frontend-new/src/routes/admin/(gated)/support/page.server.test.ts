import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

function event(options: { url?: string; form?: Record<string, string>; reply?: (call: BackendCall) => Response } = {}) {
	const api = fakeBackend(options.reply ?? (() => json([])));
	return { api, event: fakeEvent({ url: options.url ?? 'http://localhost/admin/support', form: options.form, fetch: api.fetch, locals: { accessToken: 't' } }) as never };
}

describe('support', () => {
	it('loads the open drafts, the keys, and the articles searched for', async () => {
		const { api, event: loading } = event({
			url: 'http://localhost/admin/support?q=ongkir',
		});
		expect(await load(loading)).toMatchObject({
			query: 'ongkir',
			messages: { ok: true },
			reports: { ok: true },
			drafts: { ok: true },
			keys: { ok: true },
			articles: { ok: true },
		});
		expect(api.calls.map((call) => call.url).sort()).toEqual([
			'http://api.test/api/admin/preview-share-reports',
			'http://api.test/api/admin/support/articles?q=ongkir',
			'http://api.test/api/admin/support/drafts?status=open',
			'http://api.test/api/admin/support/keys',
			'http://api.test/api/admin/support/messages?status=open',
		]);
	});

	it('replies to a person’s message, or closes it', async () => {
		const replied = event({ form: { id: 't1', body: ' Coba lagi ya. ' }, reply: () => json({ id: 't1' }) });
		expect(await actions.replyMessage(replied.event)).toMatchObject({ action: 'replyMessage', ok: true });
		expect(replied.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/support/messages/t1/reply', body: { body: 'Coba lagi ya.' } });
		expect(await actions.replyMessage(event({ form: { id: 't1', body: ' ' } }).event)).toMatchObject({ status: 400 });

		const closed = event({ form: { id: 't1' }, reply: () => json({ id: 't1' }) });
		expect(await actions.closeMessage(closed.event)).toMatchObject({ action: 'closeMessage', ok: true });
		expect(closed.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/support/messages/t1/close' });
	});

	it('closes the link to a reported app with one click', async () => {
		const closed = event({ form: { id: 's1' }, reply: () => new Response(null, { status: 204 }) });
		expect(await actions.closeApp(closed.event)).toMatchObject({ action: 'closeApp', ok: true });
		expect(closed.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/admin/preview-shares/s1' });
	});

	it('publishes a draft with the edits made to it, or dismisses it', async () => {
		const published = event({ form: { id: 'd1', title: ' Ongkir ', body: 'Gratis di atas Rp 100.000.', tags: 'ongkir, pengiriman ,' }, reply: () => json({ id: 'k1' }) });
		expect(await actions.publishDraft(published.event)).toMatchObject({ action: 'publishDraft', ok: true });
		expect(published.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/support/drafts/d1/publish', body: { title: 'Ongkir', body: 'Gratis di atas Rp 100.000.', tags: ['ongkir', 'pengiriman'], published: true } });

		const dismissed = event({ form: { id: 'd1' }, reply: () => new Response(null, { status: 204 }) });
		expect(await actions.dismissDraft(dismissed.event)).toMatchObject({ action: 'dismissDraft', ok: true });
		expect(dismissed.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/support/drafts/d1/dismiss' });
	});

	it('makes a key and hands its secret back once; revokes one', async () => {
		const made = event({ form: { name: 'Toko Bu Siti', product_name: 'Kasir' }, reply: () => json({ id: 'k1', name: 'Toko Bu Siti', secret: 'nsk_abc' }, 201) });
		expect(await actions.createKey(made.event)).toMatchObject({ action: 'createKey', ok: true, data: { secret: 'nsk_abc' } });
		expect(made.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/support/keys', body: { name: 'Toko Bu Siti', product_name: 'Kasir' } });
		const unnamed = event({ form: { name: '' } });
		expect(await actions.createKey(unnamed.event)).toMatchObject({ status: 400 });

		const revoked = event({ form: { id: 'k1' }, reply: () => new Response(null, { status: 204 }) });
		expect(await actions.revokeKey(revoked.event)).toMatchObject({ action: 'revokeKey', ok: true });
		expect(revoked.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/admin/support/keys/k1' });
	});
});
