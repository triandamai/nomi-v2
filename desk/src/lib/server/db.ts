import { AsyncLocalStorage } from 'node:async_hooks';
import postgres from 'postgres';
import { seed, seedChat, seedProjects, seedTeams, seedWiki } from './seed';

type Sql = ReturnType<typeof postgres>;

const bundledMigrationModules = import.meta.glob<string>('../../../migrations/*.sql', {
	query: '?raw',
	import: 'default',
	eager: true,
});

const requestDb = new AsyncLocalStorage<Sql>();
let client: Sql | null = null;
let ready: Promise<void> | null = null;
let migrated = false;

function createPostgresClient(url: string, opts: { max: number; fetchTypes?: boolean }): Sql {
	return postgres(url, {
		max: opts.max,
		idle_timeout: 30,
		fetch_types: opts.fetchTypes ?? true,
		transform: { undefined: null },
		onnotice: () => {},
		// Calendar days stay "2026-12-01" strings end to end, whatever the server's timezone.
		types: { date: { to: 1082, from: [1082], serialize: (x: string) => x, parse: (x: string) => x } },
	});
}

export function sql(): Sql {
	const scoped = requestDb.getStore();
	if (scoped) return scoped;
	if (!client) {
		const url = process.env.DATABASE_URL;
		if (!url) throw new Error('DATABASE_URL is not set. Copy desk/.env.example to desk/.env and point it at Postgres.');
		client = createPostgresClient(url, { max: 10 });
	}
	return client;
}

/**
 * Runs `fn` with a request-scoped Postgres connection (required on Cloudflare Workers where TCP
 * sockets cannot be shared across requests, e.g. with Hyperdrive or direct Workers sockets).
 */
export async function runWithRequestDb<T>(
	connectionString: string,
	fn: () => Promise<T>,
	waitUntil?: (promise: Promise<unknown>) => void,
): Promise<T> {
	const db = createPostgresClient(connectionString, { max: 5, fetchTypes: false });
	try {
		return await requestDb.run(db, fn);
	} finally {
		const closing = db.end({ timeout: 5 }).catch(() => {});
		if (waitUntil) waitUntil(closing);
		else await closing;
	}
}

async function loadMigrations(): Promise<Array<{ name: string; content: string }>> {
	const customDir = process.env.DESK_MIGRATIONS_DIR;
	if (customDir) {
		const { readdirSync, readFileSync } = await import('node:fs');
		const { join } = await import('node:path');
		return readdirSync(customDir)
			.filter((f) => f.endsWith('.sql'))
			.sort()
			.map((name) => ({ name, content: readFileSync(join(customDir, name), 'utf8') }));
	}

	const entries = Object.entries(bundledMigrationModules)
		.map(([path, content]) => ({
			name: path.split('/').pop() ?? path,
			content,
		}))
		.filter((entry) => entry.name.endsWith('.sql'))
		.sort((a, b) => a.name.localeCompare(b.name));

	if (entries.length > 0) return entries;

	// Fallback for non-Vite test runners where import.meta.glob isn't transformed.
	const { readdirSync, readFileSync } = await import('node:fs');
	const { join } = await import('node:path');
	const dir = join(process.cwd(), 'migrations');
	return readdirSync(dir)
		.filter((f) => f.endsWith('.sql'))
		.sort()
		.map((name) => ({ name, content: readFileSync(join(dir, name), 'utf8') }));
}

async function runMigrationsAndSeeds(db: Sql): Promise<void> {
	const migrations = await loadMigrations();
	await db.begin(async (tx) => {
		await tx`SELECT pg_advisory_xact_lock(424242)`;
		await tx`CREATE TABLE IF NOT EXISTS schema_migrations (name TEXT PRIMARY KEY, applied_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
		const done = new Set((await tx`SELECT name FROM schema_migrations`).map((r) => r.name as string));
		for (const file of migrations) {
			if (done.has(file.name)) continue;
			await tx.unsafe(file.content);
			await tx`INSERT INTO schema_migrations (name) VALUES (${file.name})`;
		}
		await seed(tx as unknown as Sql);
		await seedWiki(tx as unknown as Sql);
		await seedProjects(tx as unknown as Sql);
		await seedTeams(tx as unknown as Sql);
		await seedChat(tx as unknown as Sql);
	});
	migrated = true;
}

/** Runs pending migrations once per process/isolate (guarded by an advisory lock across replicas), then seeds an empty database. */
export function ensureReady(): Promise<void> {
	if (migrated) return Promise.resolve();
	const scoped = requestDb.getStore();
	if (scoped) {
		return runMigrationsAndSeeds(scoped);
	}
	ready ??= runMigrationsAndSeeds(sql()).catch((e) => {
		ready = null;
		throw e;
	});
	return ready;
}

export async function closeDb() {
	await client?.end({ timeout: 5 });
	client = null;
	ready = null;
	migrated = false;
}
