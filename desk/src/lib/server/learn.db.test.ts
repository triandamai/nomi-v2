import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';

const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

suite('learn pages in the database', () => {
	let db: typeof import('./db');
	let repo: typeof import('./repo');
	let learn: typeof import('./learn-repo');
	let editorId: number;

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		db = await import('./db');
		repo = await import('./repo');
		learn = await import('./learn-repo');
		await db.ensureReady();
		editorId = (await repo.createUser('budi@nomi.build', 'Budi Santoso', 'scrypt$x$y', 'admin', null)).id;
	});
	afterAll(async () => db?.closeDb());

	const input = (title: string, parentId: number | null = null) => ({ title, parentId, icon: 'page' as const, body: '', sourceUrl: null });
	const patch = (baseVersion: number, change: { title?: string; body?: string }) => ({ baseVersion, title: change.title ?? null, icon: null, body: change.body ?? null });

	it('starts empty and leaves the wiki alone', async () => {
		expect(await learn.listLearnPages()).toEqual([]);
		const { listWikiPages } = await import('./wiki-repo');
		expect(await listWikiPages()).toHaveLength(11);
	});

	it('adds sub-pages in order', async () => {
		const parent = await learn.createLearnPage(input('Prompts'), editorId);
		const first = await learn.createLearnPage(input('Landing Page Copy', parent.id), editorId);
		const second = await learn.createLearnPage(input('Cold Email', parent.id), editorId);
		expect([first.position, second.position]).toEqual([1, 2]);
		expect(first).toMatchObject({ parentId: parent.id, version: 1, updatedByName: 'Budi Santoso' });
	});

	it('changes only what was sent, and refuses a save made from an older copy', async () => {
		const page = await learn.createLearnPage({ ...input('Draf'), body: 'Isi awal' }, editorId);
		const saved = await learn.updateLearnPage(page.id, patch(1, { title: 'Draf baru' }), editorId);
		expect(saved).toMatchObject({ title: 'Draf baru', body: 'Isi awal', version: 2 });
		expect(await learn.updateLearnPage(page.id, patch(1, { body: 'Menimpa' }), editorId)).toBe('conflict');
		expect((await learn.getLearnPage(page.id))?.body).toBe('Isi awal');
		const cleared = await learn.updateLearnPage(page.id, patch(2, { title: '', body: '' }), editorId);
		expect(cleared).toMatchObject({ title: '', body: '' });
		expect(await learn.updateLearnPage(9999, patch(1, {}), editorId)).toBe('missing');
	});

	it('keeps a page that still has sub-pages', async () => {
		const parent = await learn.createLearnPage(input('Guides'), editorId);
		const child = await learn.createLearnPage(input('First customer', parent.id), editorId);
		expect(await learn.deleteLearnPage(parent.id)).toBe('has-children');
		expect(await learn.deleteLearnPage(child.id)).toMatchObject({ id: child.id, parentId: parent.id });
		expect(await learn.deleteLearnPage(parent.id)).toMatchObject({ title: 'Guides' });
		expect(await learn.deleteLearnPage(parent.id)).toBe('missing');
	});
});
