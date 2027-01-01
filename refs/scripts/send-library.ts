import { setTimeout as pause } from 'node:timers/promises';
import { checkBundle, readBundlePicture, type BundleRef, type ImportResult } from '../src/server/import-refs.ts';
import type { FolderRow, FoldersResult } from '../src/server/folders.ts';
import type { Level, LevelsResult } from '../src/server/levels.ts';
import type { NotesResult, SavedNote } from '../src/server/notes.ts';

const AT_ONCE = 6;
const ROWS_AT_ONCE = 200;

export type Site = { site: string; key: string; fetch?: typeof fetch; waits?: number[] };
export type Library = { designs: BundleRef[]; notes: SavedNote[]; levels: Level[]; folders: FolderRow[] };
export type Filled = { designs: ImportResult; notes: NotesResult; levels: LevelsResult; folders: FoldersResult };

type Sending = { part: keyof Library; body: BodyInit; name: string };

async function post({ site, key, fetch: ask = fetch, waits = [1000, 5000] }: Site, { part, body, name }: Sending): Promise<Record<string, number>> {
	const { origin } = new URL(site);
	for (const wait of [...waits, null]) {
		const response = await ask(`${origin}/api/library/${part}`, { method: 'POST', body, headers: { authorization: `Bearer ${key}`, origin } }).catch((problem: Error) => problem);
		if (response instanceof Response && response.ok) return response.json();
		const isOut = !(response instanceof Response) || response.status >= 500 || response.status === 429;
		if (!isOut) throw new Error(`${name}: ${(await response.json().catch(() => null))?.message ?? `the site answered ${response.status}`}`);
		if (wait === null) throw new Error(`${name}: ${response instanceof Response ? `the site answered ${response.status}` : response.message}`);
		await pause(wait);
	}
	throw new Error(`${name}: not sent`);
}

async function formOf({ picture: path, ...ref }: BundleRef): Promise<FormData> {
	const picture = await readBundlePicture(path);
	const form = new FormData();
	form.set('design', JSON.stringify({ ...ref, look: picture && { tag: picture.tag, palette: picture.palette } }));
	if (picture) {
		form.set('small', new Blob([picture.small]));
		form.set('large', new Blob([picture.large]));
	}
	return form;
}

function addTo(total: Record<string, number>, more: Record<string, number>): void {
	for (const [name, count] of Object.entries(more)) total[name] += count;
}

async function sendRows(site: Site, part: 'notes' | 'levels' | 'folders', rows: unknown[], total: Record<string, number>): Promise<void> {
	for (let from = 0; from < rows.length; from += ROWS_AT_ONCE) {
		addTo(total, await post(site, { part, body: JSON.stringify(rows.slice(from, from + ROWS_AT_ONCE)), name: part }));
	}
}

export async function sendLibrary(site: Site, { designs, notes, levels, folders }: Library, onProgress?: (done: number) => void): Promise<Filled> {
	checkBundle(designs);
	const filled: Filled = { designs: { added: 0, updated: 0, kept: 0 }, notes: { written: 0, kept: 0, unknown: 0 }, levels: { written: 0, unknown: 0 }, folders: { written: 0, kept: 0, unknown: 0 } };
	const waiting = designs.values();
	let done = 0;
	const work = async () => {
		for (const ref of waiting) {
			addTo(filled.designs, await post(site, { part: 'designs', body: await formOf(ref), name: ref.id }));
			onProgress?.(++done);
		}
	};
	await Promise.all(Array.from({ length: AT_ONCE }, work));
	await sendRows(site, 'notes', notes, filled.notes);
	await sendRows(site, 'levels', levels.map((level) => ({ look: '', ...level })), filled.levels);
	await sendRows(site, 'folders', folders, filled.folders);
	return filled;
}
