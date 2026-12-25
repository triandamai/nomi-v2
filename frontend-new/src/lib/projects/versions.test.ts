import { afterEach, describe, expect, it, vi } from 'vitest';
import { goBackTo, loadVersions, versionTitle, type AppVersion } from './versions';

const made = (over: Partial<AppVersion> = {}): AppVersion => ({ version: 3, by: { name: null, agent: 'Koda' }, at: '2026-12-25T07:02:00Z', summary: 'Tambah laporan harian', files: 20, restorable: true, restored_from: null, current: false, ...over });
const answers = (status: number, body: unknown = null) => vi.stubGlobal('fetch', vi.fn(async () => new Response(body === null ? null : JSON.stringify(body), { status })));

afterEach(() => vi.unstubAllGlobals());

describe('versions of an app', () => {
	it('says why an app could not go back', async () => {
		answers(204);
		expect(await goBackTo('p1', 11)).toBe('done');
		expect(fetch).toHaveBeenCalledWith('/projects/p1/versions/11/restore', { method: 'POST' });
		answers(409, { error: 'building' });
		expect(await goBackTo('p1', 11)).toBe('building');
		answers(409, { error: 'no_files' });
		expect(await goBackTo('p1', 11)).toBe('no_files');
		answers(500);
		expect(await goBackTo('p1', 11)).toBe('failed');
		vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new Error('offline'))));
		expect(await goBackTo('p1', 11)).toBe('failed');
	});

	it('loads older ones from where the list ended', async () => {
		answers(200, { versions: [made()], current: 3, has_more: false });
		expect((await loadVersions('p1', 8))?.versions).toHaveLength(1);
		expect(fetch).toHaveBeenCalledWith('/projects/p1/versions?before=8');
		answers(502);
		expect(await loadVersions('p1')).toBeNull();
	});

	it('names a version by what was asked, who changed it or where it went back to', () => {
		expect(versionTitle(made())).toBe('Tambah laporan harian');
		expect(versionTitle(made({ by: { name: 'Rani', agent: null }, summary: null }))).toBe('Changed by Rani');
		expect(versionTitle(made({ by: { name: 'Rani', agent: null }, restored_from: 2 }))).toBe('Back to version 2');
		expect(versionTitle(made({ by: { name: null, agent: null }, summary: null }))).toBe('How the project started');
	});
});
