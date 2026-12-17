import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const run = (
	name: keyof typeof actions,
	form: Record<string, string>,
	answer: Parameters<typeof fakeBackend>[0] = () => new Response(null, { status: 204 }),
) => {
	const api = fakeBackend(answer);
	return {
		api,
		result: actions[name](
			fakeEvent({
				url: 'http://localhost/settings/gen-ui',
				form,
				fetch: api.fetch,
				locals: { accessToken: 'token' },
			}) as never,
		),
	};
};

describe('Settings › Gen UI source', () => {
	it('loads saved sources and displays the active source in metadata', async () => {
		const payload = {
			sources: [
				{
					id: 's1',
					name: 'Shadcn Svelte',
					kind: 'llms_txt',
					source_url: 'https://shadcn-svelte.com/llms.txt',
					selected: true,
					content_bytes: 512,
					preview: '# Shadcn Svelte',
					fetched_at: '2026-12-13T00:00:00Z',
					created_at: '2026-12-13T00:00:00Z',
					updated_at: '2026-12-13T00:00:00Z',
				},
			],
			selected_id: 's1',
			max_sources: 20,
			max_content_bytes: 65536,
		};
		const api = fakeBackend(() => json(payload));
		const data = await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ title: 'Gen UI source', meta: 'Shadcn Svelte', selected_id: 's1' });
	});

	it('throws 503 when the backend cannot be reached', async () => {
		const api = fakeBackend(() => 'unreachable');
		expect(
			await thrown(() => load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 'token' } }) as never)),
		).toMatchObject({ status: 503 });
	});

	it('validates and creates markdown, url, and llms_txt sources', async () => {
		const emptyName = run('create', { name: ' ', kind: 'markdown', content: '# Kit' });
		expect(await emptyName.result).toMatchObject({ status: 400, data: { field: 'name' } });
		expect(emptyName.api.calls).toEqual([]);

		const emptyMd = run('create', { name: 'Kit', kind: 'markdown', content: '  ' });
		expect(await emptyMd.result).toMatchObject({ status: 400, data: { field: 'content' } });

		const mdOk = run(
			'create',
			{ name: 'Acme DS', kind: 'markdown', content: '# Button', select: 'true' },
			() => json({ id: 's1', name: 'Acme DS', kind: 'markdown', selected: true }, 201),
		);
		expect(await mdOk.result).toMatchObject({ created: { id: 's1' } });
		expect(mdOk.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/gen-ui-sources',
			body: { name: 'Acme DS', kind: 'markdown', content: '# Button', select: true },
		});

		const llmsOk = run(
			'create',
			{ name: 'Shadcn', kind: 'llms_txt', source_url: 'https://ui.shadcn.com/llms.txt', select: 'false' },
			() => json({ id: 's2', name: 'Shadcn', kind: 'llms_txt', selected: false }, 201),
		);
		expect(await llmsOk.result).toMatchObject({ created: { id: 's2' } });
		expect(llmsOk.api.calls[0].body).toEqual({
			name: 'Shadcn',
			kind: 'llms_txt',
			source_url: 'https://ui.shadcn.com/llms.txt',
			select: false,
		});

		const blocked = run(
			'create',
			{ name: 'Local', kind: 'url', source_url: 'http://127.0.0.1/docs' },
			() => json({ error: 'private_address' }, 400),
		);
		expect(await blocked.result).toMatchObject({
			status: 400,
			data: { field: 'source_url', message: 'Private or local network addresses can’t be fetched.' },
		});
	});

	it('selects a source or clears back to Nomi default', async () => {
		const pick = run('select', { source_id: 's1' }, () => json({ selected_id: 's1' }));
		expect(await pick.result).toEqual({ selected_id: 's1' });
		expect(pick.api.calls[0]).toMatchObject({
			method: 'PUT',
			url: 'http://api.test/api/gen-ui-sources/selected',
			body: { source_id: 's1' },
		});

		const clear = run('select', { source_id: '' }, () => json({ selected_id: null }));
		expect(await clear.result).toEqual({ selected_id: null });
		expect(clear.api.calls[0].body).toEqual({ source_id: null });
	});

	it('refreshes, updates, loads detail, and removes a source', async () => {
		const refreshed = run('refresh', { id: 's2' }, () => json({ id: 's2', name: 'Shadcn' }));
		expect(await refreshed.result).toEqual({ refreshed: { id: 's2', name: 'Shadcn' } });
		expect(refreshed.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/gen-ui-sources/s2/refresh',
		});

		const detail = run('loadDetail', { id: 's2' }, () => json({ id: 's2', content: '# Full' }));
		expect(await detail.result).toEqual({ detail: { id: 's2', content: '# Full' } });

		const updated = run(
			'update',
			{ id: 's1', name: 'Acme v2', content: '# Updated' },
			() => json({ id: 's1', name: 'Acme v2', content: '# Updated' }),
		);
		expect(await updated.result).toEqual({ updated: { id: 's1', name: 'Acme v2', content: '# Updated' } });

		const removed = run('remove', { id: 's1' });
		expect(await removed.result).toEqual({ removed: 's1' });
		expect(removed.api.calls[0]).toMatchObject({
			method: 'DELETE',
			url: 'http://api.test/api/gen-ui-sources/s1',
		});
	});
});
