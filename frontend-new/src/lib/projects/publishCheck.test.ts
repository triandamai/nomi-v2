import { afterEach, describe, expect, it, vi } from 'vitest';
import { loadCheck, publishWith, withTable, type DataTable, type PublishCheck } from './publishCheck';

const check: PublishCheck = { ready: false, items: [{ id: 'tables_locked', ok: false, detail: 'Tabel pesanan bisa dibaca semua orang' }], data: { first_publish: true, tables: [] } };
const answers = (status: number, body: unknown) => vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(body), { status })));

describe('checking and publishing', () => {
	afterEach(() => vi.unstubAllGlobals());

	it('a check that can’t be read is no check', async () => {
		answers(200, check);
		expect(await loadCheck('p1')).toEqual(check);
		expect(fetch).toHaveBeenCalledExactlyOnceWith('/projects/p1/deploy/check');
		answers(502, { error: 'no answer' });
		expect(await loadCheck('p1')).toBeNull();
		vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('offline'))));
		expect(await loadCheck('p1')).toBeNull();
	});

	it('a publish says how it went', async () => {
		answers(202, { id: 'x', status: 'running' });
		expect(await publishWith('p1', ['menu'])).toEqual({ started: true });
		expect(fetch).toHaveBeenCalledExactlyOnceWith('/projects/p1/deploy', expect.objectContaining({ method: 'POST', body: '{"data_tables":["menu"]}' }));
		answers(409, { error: 'check_failed', check, fixing: true });
		expect(await publishWith('p1', [])).toEqual({ notSafe: check, fixing: true });
		answers(422, { error: 'nothing to publish yet' });
		expect(await publishWith('p1', [])).toEqual({ refused: 'nothing to publish yet' });
		answers(409, { error: 'a publish is already running' });
		expect(await publishWith('p1', [])).toEqual({ refused: 'a publish is already running' });
		vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('offline'))));
		expect(await publishWith('p1', [])).toEqual({ refused: '' });
	});

	it('a table comes with what it needs and leaves with what needs it', () => {
		const table = (name: string, needs: string[] = []): DataTable => ({ name, rows: 1, suggested: true, cannot: null, needs });
		const tables = [table('category'), table('product', ['category']), table('variant', ['product', 'category']), table('hours')];
		expect(withTable([], 'variant', true, tables)).toEqual(['category', 'product', 'variant']);
		expect(withTable(['category', 'product', 'variant', 'hours'], 'category', false, tables)).toEqual(['hours']);
		expect(withTable(['category', 'product', 'variant'], 'variant', false, tables)).toEqual(['category', 'product']);
	});
});
