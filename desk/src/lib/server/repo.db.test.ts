import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';

// Runs against a real Postgres: DESK_TEST_DATABASE_URL (CI provides one). Each run gets a fresh schema.
const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

suite('database', () => {
	let repo: typeof import('./repo');
	let db: typeof import('./db');

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		db = await import('./db');
		repo = await import('./repo');
		await db.ensureReady();
	});
	afterAll(async () => db?.closeDb());

	it('migrates and seeds the meeting plan once', async () => {
		await db.ensureReady();
		const ws = await repo.loadWorkspace('2026-12-01');
		expect(ws.members.map((m) => m.name)).toEqual(['Mario', 'Trian', 'Brama', 'Herry', 'Alfi', 'Azdi']);
		expect(ws.items.filter((i) => i.area === 'launch')).toHaveLength(4);
		expect(ws.budget.find((b) => b.item === 'X Premium (Grok)')).toMatchObject({ qty: 4, unit: 30, currency: 'USD' });
		expect(ws.settings.rotation).toHaveLength(6);
	});

	it('fills the @nomibuild rotation ahead and never re-creates a deleted slot', async () => {
		const made = await repo.ensureRotation('2026-12-01', 5);
		expect(made).toBe(20);
		let ws = await repo.loadWorkspace('2026-12-01');
		const nomi = ws.posts.filter((p) => p.account === 'nomi');
		const names = Object.fromEntries(ws.members.map((m) => [m.id, m.name]));
		expect(nomi.slice(0, 7).map((p) => `${p.date} ${names[p.ownerId!]}`)).toEqual([
			'2026-12-01 Mario', '2026-12-03 Trian', '2026-12-05 Brama', '2026-12-06 Herry', '2026-12-08 Alfi', '2026-12-10 Azdi', '2026-12-12 Mario',
		]);
		await repo.deletePost(nomi[1].id);
		expect(await repo.ensureRotation('2026-12-01', 5)).toBe(0);
		expect(await repo.ensureRotation('2026-12-08', 5)).toBe(4); // one more week rolls in
		ws = await repo.loadWorkspace('2026-12-08');
		expect(ws.posts.some((p) => p.date === '2026-12-03' && p.account === 'nomi')).toBe(false);
	});

	it('keeps posts, stats time, votes and DMs', async () => {
		const ws = await repo.loadWorkspace('2026-12-01');
		const trian = ws.members.find((m) => m.name === 'Trian')!.id;
		const p = await repo.createPost({ title: 'Building with Bu Sari', account: 'personal', ownerId: trian, platform: 'Instagram', format: 'Reel', pillar: 'UMKM story', status: 'scheduled', date: '2026-12-02', time: '19:00', driveUrl: 'https://drive.google.com/x', postUrl: '', caption: '', refs: [], stats: null, ideaId: null }, trian);
		expect(p.statsAt).toBeNull();
		const posted = await repo.setPostStatus(p.id, 'posted', '2026-12-01');
		expect(posted!.date).toBe('2026-12-01');
		const withStats = await repo.updatePost(p.id, { ...p, status: 'posted', date: '2026-12-01', stats: { views: 4200, likes: 300 }, ideaId: null });
		expect(withStats!.stats).toEqual({ views: 4200, likes: 300 });
		expect(withStats!.statsAt).not.toBeNull();

		const i = await repo.createIdea({ text: 'POV: warung goes online', refs: [], pillar: '', platform: '', status: 'open' }, trian);
		expect((await repo.toggleVote(i.id, trian))!.votes).toEqual([trian]);
		expect((await repo.toggleVote(i.id, trian))!.votes).toEqual([]);

		await repo.setDms(trian, '2026-12-01', 7);
		await repo.setDms(trian, '2026-12-01', 10);
		expect((await repo.loadWorkspace('2026-12-01')).dms).toEqual([{ memberId: trian, date: '2026-12-01', count: 10 }]);
	});

	it('signs in through sessions and single-use invites', async () => {
		const u = await repo.createUser('mario@nomi.build', 'Mario', 'scrypt$x$y', 'admin', 1);
		const { token } = await repo.createSession(u.id);
		expect((await repo.sessionUser(token))?.email).toBe('mario@nomi.build');
		await repo.deleteSession(token);
		expect(await repo.sessionUser(token)).toBeNull();

		const inv = await repo.createInvite('trian@nomi.build', 2, 'member', u.id);
		expect(await repo.findInvite(inv)).toMatchObject({ email: 'trian@nomi.build', memberName: 'Trian' });
		expect(await repo.useInvite(inv)).toBe(true);
		expect(await repo.useInvite(inv)).toBe(false);
		expect(await repo.findInvite(inv)).toBeNull();
	});
});
