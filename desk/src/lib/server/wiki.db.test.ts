import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';

const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

suite('wiki database and permissions', () => {
	let db: typeof import('./db');
	let repo: typeof import('./repo');
	let wikiRepo: typeof import('./wiki-repo');

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		db = await import('./db');
		repo = await import('./repo');
		wikiRepo = await import('./wiki-repo');
		await db.ensureReady();
	});
	afterAll(async () => db?.closeDb());

	it('seeds 11 wiki chapters once and grants wiki edit access to founders only by default', async () => {
		await db.ensureReady();
		const pages = await wikiRepo.listWikiPages();
		expect(pages).toHaveLength(11);

		const ws = await repo.loadWorkspace('2026-12-01');
		const founders = ws.members.filter((m) => m.isFounder);
		const staff = ws.members.filter((m) => !m.isFounder);
		expect(founders.every((m) => m.canEditWiki)).toBe(true);
		expect(staff.every((m) => !m.canEditWiki)).toBe(true);

		const mario = ws.members.find((m) => m.name === 'Mario')!;
		const alfi = ws.members.find((m) => m.name === 'Alfi')!;
		const trian = ws.members.find((m) => m.name === 'Trian')!;

		const marioUser = await repo.createUser('mario@nomi.build', 'Mario', 'scrypt$x$y', 'admin', mario.id);
		const trianUser = await repo.createUser('trian@nomi.build', 'Trian', 'scrypt$x$y', 'member', trian.id);
		const alfiUser = await repo.createUser('alfi@nomi.build', 'Alfi', 'scrypt$x$y', 'member', alfi.id);

		expect(marioUser.isFounder).toBe(true);
		expect(marioUser.canEditWiki).toBe(true);
		expect(trianUser.isFounder).toBe(true);
		expect(trianUser.canEditWiki).toBe(true);
		expect(alfiUser.isFounder).toBe(false);
		expect(alfiUser.canEditWiki).toBe(false);

		await repo.updateMember(alfi.id, { canEditWiki: true });
		const { token } = await repo.createSession(alfiUser.id);
		expect((await repo.sessionUser(token))?.canEditWiki).toBe(true);

		await repo.updateMember(alfi.id, { canEditWiki: false });
		expect((await repo.sessionUser(token))?.canEditWiki).toBe(false);
	});

	it('creates, updates, records revisions, restores, and deletes wiki pages', async () => {
		const users = await repo.listAccounts();
		const editor = users.find((u) => u.email === 'mario@nomi.build')!;

		const created = await wikiRepo.createWikiPage(
			{
				title: 'Support Escalation Playbook',
				slug: 'support-escalation-playbook',
				space: 'gtm',
				audience: 'non-technical',
				summary: 'How we triage user reports.',
				body: '# Support Escalation\n\nFirst draft.',
				brainTab: 'playbook',
				position: 99,
				note: 'Initial draft',
			},
			editor.id,
		);
		expect(created.slug).toBe('support-escalation-playbook');
		expect(created.updatedByName).toBe('Mario');

		const updated = await wikiRepo.updateWikiPage(
			created.slug,
			{
				title: 'Support Escalation Playbook',
				slug: created.slug,
				space: 'gtm',
				audience: 'non-technical',
				summary: 'Updated triage SLA.',
				body: '# Support Escalation\n\nSecond draft with SLA.',
				brainTab: 'playbook',
				position: 99,
				note: 'Added SLA',
			},
			editor.id,
		);
		expect(updated?.body).toContain('Second draft');

		const revs = await wikiRepo.listWikiRevisions(created.id);
		expect(revs).toHaveLength(2);
		expect(revs[0].note).toBe('Added SLA');
		expect(revs[1].note).toBe('Initial draft');

		const restored = await wikiRepo.restoreWikiRevision(created.slug, revs[1].id, editor.id);
		expect(restored?.body).toContain('First draft.');
		expect(await wikiRepo.listWikiRevisions(created.id)).toHaveLength(3);

		const deletedTitle = await wikiRepo.deleteWikiPage(created.slug);
		expect(deletedTitle).toBe('Support Escalation Playbook');
		expect(await wikiRepo.getWikiPage(created.slug)).toBeNull();
	});
});
