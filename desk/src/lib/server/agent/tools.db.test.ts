import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import type { AgentStep } from '$lib/domain/types';

// Runs Nomi's tools against a real Postgres, without calling the model.
const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

suite('Nomi agent tools', () => {
	let db: typeof import('../db');
	let repo: typeof import('../repo');
	let tools: Awaited<ReturnType<typeof import('./tools').deskTools>>;
	const steps: AgentStep[] = [];
	const call = async (name: string, input: Record<string, unknown>) => {
		const t = tools.find((x) => x.name === name)!;
		return String(await t.run(input as never));
	};

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		db = await import('../db');
		repo = await import('../repo');
		await db.ensureReady();
		await repo.ensureRotation('2026-12-01', 2);
		const { deskTools } = await import('./tools');
		tools = deskTools({ memberId: 1, actorName: 'Mario', emit: (s) => steps.push(s) });
	});
	afterAll(async () => db?.closeDb());

	it('reads the desk, rotation and voice', async () => {
		const o = JSON.parse(await call('get_overview', {}));
		expect(o.rotationOrder).toEqual(['Mario', 'Trian', 'Brama', 'Herry', 'Alfi', 'Azdi']);
		expect(o.voice).toContain('Bahasa Indonesia');
		expect(steps.at(-1)).toMatchObject({ tool: 'get_overview', ok: true });
	});

	it('creates a post for a teammate by name and refuses duplicates and strangers', async () => {
		const r = JSON.parse(await call('create_post', { title: 'Warung Bu Sari go online', account: 'personal', owner: 'trian', platform: 'Instagram', format: 'Reel', date: '2026-12-04', time: '19:00', status: 'scheduled', caption: 'Hook: ...' }));
		expect(r.ok).toBe(true);
		expect(await call('create_post', { title: 'Warung Bu Sari go online', account: 'personal', owner: 'Trian', platform: 'Instagram', date: '2026-12-04', status: 'scheduled' })).toMatch(/already on that day/);
		expect(await call('create_post', { title: 'Something', account: 'personal', owner: 'Budi', platform: 'X', date: '2026-12-04', status: 'scheduled' })).toMatch(/no team member called Budi/);
		const ws = await repo.loadWorkspace('2026-12-01');
		expect(ws.posts.find((p) => p.id === r.id)).toMatchObject({ ownerId: 2, caption: 'Hook: ...', createdBy: 1 });
		expect(ws.activity[0].summary).toBe('Nomi (for Mario) scheduled “Warung Bu Sari go online”');
	});

	it('gives a rotation slot its topic but leaves posted content alone', async () => {
		const ws = await repo.loadWorkspace('2026-12-01');
		const slot = ws.posts.find((p) => p.date === '2026-12-03' && p.account === 'nomi')!;
		expect(JSON.parse(await call('update_post', { id: slot.id, title: 'Sehari di meja Nomi', caption: 'Script...' })).ok).toBe(true);
		const after = (await repo.loadWorkspace('2026-12-01')).posts.find((p) => p.id === slot.id)!;
		expect(after).toMatchObject({ title: 'Sehari di meja Nomi', ownerId: slot.ownerId, date: '2026-12-03', time: '17:00' });
		expect(steps.at(-1)?.label).toMatch(/^Set the topic/);

		await repo.setPostStatus(slot.id, 'posted', '2026-12-03');
		expect(await call('update_post', { id: slot.id, title: 'Changed' })).toMatch(/already up/);
	});

	it('loads skills with the desk adapter and checks text', async () => {
		const s = await call('load_skill', { name: 'ig-reel' });
		expect(s).toMatch(/^NOMI DESK ADAPTER/);
		expect(s).toContain('# ig-reel');
		const h = JSON.parse(await call('humanize_text', { text: 'Leverage this — seriously.' }));
		expect(h.text).not.toContain('—');
		const f = JSON.parse(await call('get_hook_formulas', {}));
		expect(f.formulas).toHaveLength(26);
		expect(f.formulas[0].match).toBeUndefined();
	});
});
