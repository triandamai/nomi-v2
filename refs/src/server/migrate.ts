import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import type postgres from 'postgres';

const MIGRATION_LOCK = 727_001;

export async function migrate(db: postgres.Sql, folder = join(process.cwd(), 'migrations')): Promise<void> {
	const names = readdirSync(folder)
		.filter((name) => name.endsWith('.sql'))
		.sort();
	await db.begin(async (tx) => {
		await tx`SELECT pg_advisory_xact_lock(${MIGRATION_LOCK})`;
		await tx`CREATE TABLE IF NOT EXISTS schema_migrations (name TEXT PRIMARY KEY, applied_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
		const applied = new Set((await tx<{ name: string }[]>`SELECT name FROM schema_migrations`).map((row) => row.name));
		for (const name of names.filter((name) => !applied.has(name))) {
			await tx.unsafe(readFileSync(join(folder, name), 'utf8'));
			await tx`INSERT INTO schema_migrations (name) VALUES (${name})`;
		}
	});
}
