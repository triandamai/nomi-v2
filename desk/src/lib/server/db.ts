import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import postgres from 'postgres';
import { seed, seedChat, seedProjects, seedTeams, seedWiki } from './seed';

type Sql = ReturnType<typeof postgres>;
let client: Sql | null = null;
let ready: Promise<void> | null = null;

export function sql(): Sql {
	if (!client) {
		const url = process.env.DATABASE_URL;
		if (!url) throw new Error('DATABASE_URL is not set. Copy desk/.env.example to desk/.env and point it at Postgres.');
		client = postgres(url, {
			max: 10,
			idle_timeout: 30,
			transform: { undefined: null },
			onnotice: () => {},
			// Calendar days stay "2026-12-01" strings end to end, whatever the server's timezone.
			types: { date: { to: 1082, from: [1082], serialize: (x: string) => x, parse: (x: string) => x } },
		});
	}
	return client;
}

/** Runs pending migrations once per process (guarded by an advisory lock across replicas), then seeds an empty database. */
export function ensureReady(): Promise<void> {
	ready ??= (async () => {
		const db = sql();
		await db.begin(async (tx) => {
			await tx`SELECT pg_advisory_xact_lock(424242)`;
			await tx`CREATE TABLE IF NOT EXISTS schema_migrations (name TEXT PRIMARY KEY, applied_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
			const done = new Set((await tx`SELECT name FROM schema_migrations`).map((r) => r.name as string));
			const dir = process.env.DESK_MIGRATIONS_DIR ?? join(process.cwd(), 'migrations');
			for (const file of readdirSync(dir).filter((f) => f.endsWith('.sql')).sort()) {
				if (done.has(file)) continue;
				await tx.unsafe(readFileSync(join(dir, file), 'utf8'));
				await tx`INSERT INTO schema_migrations (name) VALUES (${file})`;
			}
			await seed(tx as unknown as Sql);
			await seedWiki(tx as unknown as Sql);
			await seedProjects(tx as unknown as Sql);
			await seedTeams(tx as unknown as Sql);
			await seedChat(tx as unknown as Sql);
		});
	})().catch((e) => {
		ready = null;
		throw e;
	});
	return ready;
}

export async function closeDb() {
	await client?.end({ timeout: 5 });
	client = null;
	ready = null;
}
