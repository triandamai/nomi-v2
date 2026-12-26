import { AsyncLocalStorage } from 'node:async_hooks';
import postgres from 'postgres';
import { migrate } from './migrate.ts';

const MOST_PER_REQUEST = 4;

const ownDb = new AsyncLocalStorage<postgres.Sql>();
let shared: postgres.Sql | null = null;
let isReady = false;
let ready: Promise<void> | null = null;

const connect = (url: string, max: number) => postgres(url, { max, idle_timeout: 30, onnotice: () => {} });

export function sql(): postgres.Sql {
	const own = ownDb.getStore();
	if (own) return own;
	if (!shared) {
		const url = process.env.DATABASE_URL;
		if (!url) throw new Error('DATABASE_URL is not set. Copy refs/.env.example to refs/.env and point it at Postgres.');
		shared = connect(url, 10);
	}
	return shared;
}

export async function runWithOwnDb<T>(url: string, run: () => Promise<T>, afterAnswer: (closing: Promise<unknown>) => void): Promise<T> {
	const db = connect(url, MOST_PER_REQUEST);
	try {
		return await ownDb.run(db, run);
	} finally {
		afterAnswer(db.end({ timeout: 5 }));
	}
}

async function prepare(): Promise<void> {
	await migrate(sql());
	isReady = true;
}

export async function ensureReady(): Promise<void> {
	if (isReady) return;
	if (ownDb.getStore()) return prepare();
	ready ??= prepare().finally(() => {
		ready = null;
	});
	return ready;
}

export async function closeDb(): Promise<void> {
	await shared?.end({ timeout: 5 });
	shared = null;
	isReady = false;
}
