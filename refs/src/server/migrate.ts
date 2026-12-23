import type postgres from 'postgres';
import { platform } from './platform.ts';

const MIGRATION_LOCK = 727_001;

export async function migrate(db: postgres.Sql): Promise<void> {
	const migrations = platform
		.migrations()
		.filter(({ name }) => name.endsWith('.sql'))
		.sort((a, b) => (a.name < b.name ? -1 : 1));
	await db.begin(async (tx) => {
		await tx`SELECT pg_advisory_xact_lock(${MIGRATION_LOCK})`;
		await tx`CREATE TABLE IF NOT EXISTS schema_migrations (name TEXT PRIMARY KEY, applied_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
		const applied = new Set((await tx<{ name: string }[]>`SELECT name FROM schema_migrations`).map((row) => row.name));
		for (const { name, text } of migrations.filter(({ name }) => !applied.has(name))) {
			await tx.unsafe(text);
			await tx`INSERT INTO schema_migrations (name) VALUES (${name})`;
		}
	});
}
