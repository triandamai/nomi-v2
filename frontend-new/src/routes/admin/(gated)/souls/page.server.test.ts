import { beforeEach, describe, expect, it, vi } from 'vitest';

const { getJson, act } = vi.hoisted(() => ({
	getJson: vi.fn(),
	act: vi.fn(),
}));

vi.mock('$lib/server/admin', async (importOriginal) => {
	const actual = await importOriginal<typeof import('$lib/server/admin')>();
	return {
		...actual,
		getJson,
		act,
	};
});

import { actions as listActions, load as loadList } from './+page.server';
import { actions as detailActions, load as loadDetail } from './[group]/[slug]/+page.server';

const formEvent = (fields: Record<string, string>, params: Record<string, string> = {}) => {
	const form = new FormData();
	for (const [k, v] of Object.entries(fields)) form.set(k, v);
	return {
		params,
		request: new Request('https://nomi.test', { method: 'POST', body: form }),
	};
};

describe('/admin/souls server load and actions', () => {
	beforeEach(() => {
		getJson.mockReset();
		act.mockReset();
	});

	it('loads grouped system souls from /api/admin/souls and triggers sync', async () => {
		getJson.mockResolvedValue({
			ok: true,
			data: { s3_enabled: true, disk_dir: './data/souls', groups: [{ id: 'core', items: [] }] },
		});
		const result = (await loadList({} as never)) as { souls: { ok: boolean } };
		expect(getJson).toHaveBeenCalledWith(expect.anything(), '/api/admin/souls');
		expect(result.souls.ok).toBe(true);

		act.mockResolvedValue({ ok: true, action: 'sync' });
		await listActions.sync({} as never);
		expect(act).toHaveBeenCalledWith(expect.anything(), 'sync', '/api/admin/souls/sync', 'POST');
	});

	it('loads one soul detail and validates save, reset, and rollback actions', async () => {
		getJson.mockResolvedValue({
			ok: true,
			data: { id: 'agents/money', name: 'Dana', group: 'agents', slug: 'money' },
		});
		const detail = (await loadDetail({ params: { group: 'agents', slug: 'money' } } as never)) as {
			title: string;
		};
		expect(getJson).toHaveBeenCalledWith(expect.anything(), '/api/admin/souls/agents/money');
		expect(detail.title).toBe('Dana');

		const emptySave = (await detailActions.save(
			formEvent({ raw_markdown: '   ' }, { group: 'agents', slug: 'money' }) as never,
		)) as { status?: number };
		expect(emptySave.status).toBe(400);
		expect(act).not.toHaveBeenCalled();

		act.mockResolvedValue({ ok: true, action: 'save' });
		await detailActions.save(
			formEvent({ raw_markdown: '---\nid: agents/money\n---\n\nHi' }, { group: 'agents', slug: 'money' }) as never,
		);
		expect(act).toHaveBeenCalledWith(
			expect.anything(),
			'save',
			'/api/admin/souls/agents/money',
			'PUT',
			{ raw_markdown: '---\nid: agents/money\n---\n\nHi' },
		);

		await detailActions.reset(formEvent({}, { group: 'agents', slug: 'money' }) as never);
		expect(act).toHaveBeenCalledWith(
			expect.anything(),
			'reset',
			'/api/admin/souls/agents/money/reset',
			'POST',
		);

		await detailActions.rollback(
			formEvent({ version: '2' }, { group: 'agents', slug: 'money' }) as never,
		);
		expect(act).toHaveBeenCalledWith(
			expect.anything(),
			'rollback',
			'/api/admin/souls/agents/money/rollback',
			'POST',
			{ version: 2 },
		);
	});
});
