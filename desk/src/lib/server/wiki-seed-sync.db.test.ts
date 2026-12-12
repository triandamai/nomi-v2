import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import type { WikiSeedChapter } from '$lib/domain/wiki-seed';

const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

const chapter = (slug: string, body: string, title = `Chapter ${slug}`): WikiSeedChapter => ({
	slug,
	space: 'design',
	audience: 'everyone',
	title,
	summary: `Summary of ${slug}`,
	brainTab: 'design',
	position: 1,
	body,
});

suite('wiki follows the handbook seed without overwriting team edits', () => {
	let db: typeof import('./db');
	let seed: typeof import('./seed');
	let wikiRepo: typeof import('./wiki-repo');
	let editorId = 0;

	const page = async (slug: string) => (await db.sql()`SELECT title, summary, body, seed_hash FROM wiki_pages WHERE slug = ${slug}`)[0];
	const notes = async (slug: string) =>
		(await db.sql()`SELECT r.note FROM wiki_revisions r JOIN wiki_pages p ON p.id = r.page_id WHERE p.slug = ${slug} ORDER BY r.id`).map((r) => r.note as string);
	const sync = (chapters: WikiSeedChapter[]) => db.sql().begin((tx) => seed.seedWiki(tx as never, chapters));

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		db = await import('./db');
		seed = await import('./seed');
		wikiRepo = await import('./wiki-repo');
		await db.ensureReady();
		editorId = (await db.sql()`INSERT INTO users (email, name, password_hash, role) VALUES ('budi.santoso@nomi.build', 'Budi Santoso', 'hash', 'admin') RETURNING id`)[0].id;
		await db.sql()`DELETE FROM wiki_pages`;
	});
	afterAll(async () => db?.closeDb());

	it('fills an empty wiki and remembers which seed each page came from', async () => {
		await sync([chapter('tokens', '# Tokens v1'), chapter('lint', '# Lint v1')]);
		expect(await page('tokens')).toMatchObject({ body: '# Tokens v1' });
		expect((await page('tokens')).seed_hash).toMatch(/^[0-9a-f]{64}$/);
		expect(await notes('tokens')).toEqual(['Initial verified handbook']);
	});

	it('updates a page nobody edited when the handbook changes, with a revision', async () => {
		await sync([chapter('tokens', '# Tokens v2', 'Tokens, rules and lint'), chapter('lint', '# Lint v1')]);
		expect(await page('tokens')).toMatchObject({ title: 'Tokens, rules and lint', body: '# Tokens v2' });
		expect(await notes('tokens')).toEqual(['Initial verified handbook', 'Handbook update']);
	});

	it('keeps a page the team edited, even when the handbook changes', async () => {
		await wikiRepo.updateWikiPage('lint', { slug: 'lint', space: 'design', audience: 'everyone', title: 'Lint', summary: 'Ours', body: '# Lint, our notes', brainTab: 'design', position: 1, note: '' }, editorId);
		await sync([chapter('tokens', '# Tokens v2', 'Tokens, rules and lint'), chapter('lint', '# Lint v2')]);
		expect(await page('lint')).toMatchObject({ body: '# Lint, our notes', summary: 'Ours' });
	});

	it('does nothing on a second run', async () => {
		const chapters = [chapter('tokens', '# Tokens v2', 'Tokens, rules and lint'), chapter('lint', '# Lint v2')];
		await sync(chapters);
		const before = [await notes('tokens'), await notes('lint')];
		await sync(chapters);
		expect([await notes('tokens'), await notes('lint')]).toEqual(before);
	});

	it('does not bring back a chapter the team deleted', async () => {
		await db.sql()`DELETE FROM wiki_pages WHERE slug = 'lint'`;
		await sync([chapter('tokens', '# Tokens v2', 'Tokens, rules and lint'), chapter('lint', '# Lint v2')]);
		expect(await page('lint')).toBeUndefined();
	});

	it('adopts pages seeded before seed tracking: untouched ones update, edited ones stay', async () => {
		await db.sql()`DELETE FROM wiki_pages`;
		for (const [slug, body] of [['old-untouched', '# Pen era'], ['old-edited', '# Pen era'], ['old-current', '# Already current']]) {
			const [p] = await db.sql()`INSERT INTO wiki_pages (slug, space, audience, title, summary, body, brain_tab, position) VALUES (${slug}, 'design', 'everyone', ${`Chapter ${slug}`}, ${`Summary of ${slug}`}, ${body}, 'design', 1) RETURNING id`;
			await db.sql()`INSERT INTO wiki_revisions (page_id, title, summary, body, note) VALUES (${p.id}, ${`Chapter ${slug}`}, ${`Summary of ${slug}`}, ${body}, 'Initial verified handbook')`;
		}
		await wikiRepo.updateWikiPage('old-edited', { slug: 'old-edited', space: 'design', audience: 'everyone', title: 'Chapter old-edited', summary: 'Summary of old-edited', body: '# Pen era, with our fixes', brainTab: 'design', position: 1, note: '' }, editorId);
		await wikiRepo.updateWikiPage('old-current', { slug: 'old-current', space: 'design', audience: 'everyone', title: 'Chapter old-current', summary: 'Summary of old-current', body: '# Code first', brainTab: 'design', position: 1, note: '' }, editorId);

		await sync([chapter('old-untouched', '# Code first'), chapter('old-edited', '# Code first'), chapter('old-current', '# Code first')]);

		expect(await page('old-untouched')).toMatchObject({ body: '# Code first' });
		expect(await notes('old-untouched')).toEqual(['Initial verified handbook', 'Handbook update']);
		expect(await page('old-edited')).toMatchObject({ body: '# Pen era, with our fixes', seed_hash: null });
		expect((await page('old-current')).seed_hash).toMatch(/^[0-9a-f]{64}$/);
		expect(await notes('old-current')).toHaveLength(2);
	});
});
