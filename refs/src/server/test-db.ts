import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';

export type SampleRef = {
	id: string;
	title: string;
	kind: string;
	folder: string;
	styles: string[];
	topics: string[];
	moves: string[];
	uses: string[];
	readable: string;
	note: string;
	subject: string;
	character: string;
	take: string;
	skip: string;
	state: 'waiting' | 'live' | 'hidden';
	width: number | null;
	height: number | null;
};

export type TestDb = { add: (...refs: SampleRef[]) => Promise<void>; close: () => Promise<void> };

export const sampleRef = (id: string, changes: Partial<Omit<SampleRef, 'id'>> = {}): SampleRef => ({
	id,
	title: `Design ${id}`,
	kind: 'poster',
	folder: '',
	styles: ['type'],
	topics: [],
	moves: [],
	uses: [],
	readable: '',
	note: '',
	subject: 'other',
	character: 'calm',
	take: '',
	skip: '',
	state: 'live',
	width: 736,
	height: 981,
	...changes,
});

export async function openTestDb(): Promise<TestDb> {
	const url = process.env.REFS_TEST_DATABASE_URL;
	if (!url || !new URL(url).pathname.endsWith('_test')) throw new Error('REFS_TEST_DATABASE_URL must name a database that ends in _test.');
	const admin = postgres(url, { max: 1, onnotice: () => {} });
	await admin`DROP SCHEMA IF EXISTS public CASCADE`;
	await admin`CREATE SCHEMA public`;
	await admin.end();
	await closeDb();
	process.env.DATABASE_URL = url;
	await ensureReady();
	return {
		add: async (...refs) => {
			const rows = refs.map(({ width, height, ...ref }) => ({ ...ref, picture_width: width, picture_height: height, picture_tag: width && `tag-${ref.id}` }));
			for (const row of rows) await sql()`INSERT INTO refs ${sql()(row)}`;
		},
		close: closeDb,
	};
}

const partsOf = (colour: string) => [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16));

export function isNearly(colour: string, wanted: string): boolean {
	return partsOf(colour).every((part, i) => Math.abs(part - partsOf(wanted)[i]) <= 2);
}
