import postgres from 'postgres';
import { migrate } from './migrate.ts';

let client: postgres.Sql | null = null;
let ready: Promise<void> | null = null;

export function sql(): postgres.Sql {
	if (!client) {
		const url = process.env.DATABASE_URL;
		if (!url) throw new Error('DATABASE_URL is not set. Copy refs/.env.example to refs/.env and point it at Postgres.');
		client = postgres(url, { max: 10, idle_timeout: 30, onnotice: () => {} });
	}
	return client;
}

export function ensureReady(): Promise<void> {
	ready ??= migrate(sql()).catch((problem) => {
		ready = null;
		throw problem;
	});
	return ready;
}

export async function closeDb(): Promise<void> {
	await client?.end({ timeout: 5 });
	client = null;
	ready = null;
}
