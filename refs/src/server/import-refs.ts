import { readFile } from 'node:fs/promises';
import type postgres from 'postgres';
import { isWebAddress, labelProblem, type RefLabels } from '../lib/ref-labels.ts';
import { isRefId, pictureKey, type PictureStore } from './pictures.ts';
import { preparePicture, type PreparedPicture } from './prepare-picture.ts';
import { WrongRow } from './wrong-row.ts';

const AT_ONCE = 6;

export type BundleRef = Omit<RefLabels, 'uses' | 'folder'> & {
	id: string;
	title: string;
	maker: string;
	sourceUrl: string | null;
	foundIn: string[];
	take: string;
	skip: string;
	picture: string | null;
};

export type PlainRef = Omit<BundleRef, 'picture'>;
export type ImportResult = { added: number; updated: number; kept: number };

function problemWith(ref: PlainRef): string | null {
	if (!isRefId(ref.id)) return 'It is not a reference id.';
	if (!ref.title.trim()) return 'It has no title.';
	if (ref.sourceUrl !== null && !isWebAddress(ref.sourceUrl)) return `"${ref.sourceUrl}" is not a web address.`;
	return labelProblem(ref);
}

export function checkRef(ref: PlainRef): void {
	const problem = problemWith(ref);
	if (problem) throw new WrongRow(`${ref.id}: ${problem}`);
}

export function checkBundle(refs: BundleRef[]): void {
	const seen = new Set<string>();
	for (const ref of refs) {
		if (seen.has(ref.id)) throw new WrongRow(`${ref.id} is in the bundle more than once.`);
		seen.add(ref.id);
		checkRef(ref);
	}
}

export async function savePicture(store: PictureStore, id: string, { small, large, width, height, palette, tag }: PreparedPicture) {
	await Promise.all([store.save(pictureKey(id, 'small'), small), store.save(pictureKey(id, 'large'), large)]);
	return { picture_width: width, picture_height: height, picture_tag: tag, palette };
}

export async function saveDesign(db: postgres.Sql, store: PictureStore, ref: PlainRef, pictureOf: () => Promise<PreparedPicture | null>): Promise<keyof ImportResult> {
	const [existing] = await db<{ edited: boolean }[]>`SELECT edited_at IS NOT NULL AS edited FROM refs WHERE id = ${ref.id}`;
	if (existing?.edited) return 'kept';
	const { sourceUrl, foundIn, ...plain } = ref;
	const picture = await pictureOf();
	const saved = picture ? await savePicture(store, ref.id, picture) : { picture_width: null, picture_height: null, picture_tag: null, palette: [] as string[] };
	const row = { ...plain, source_url: sourceUrl, found_in: foundIn, ...saved };
	const [written] = await db`
		INSERT INTO refs ${db(row)}
		ON CONFLICT (id) DO UPDATE SET ${db(row)} WHERE refs.edited_at IS NULL
		RETURNING id`;
	if (!written) return 'kept';
	return existing ? 'updated' : 'added';
}

export const readBundlePicture = async (path: string | null) => (path ? preparePicture(await readFile(path)) : null);

export async function importRefs(db: postgres.Sql, store: PictureStore, refs: BundleRef[], onProgress?: (done: number) => void): Promise<ImportResult> {
	checkBundle(refs);
	const result: ImportResult = { added: 0, updated: 0, kept: 0 };
	const waiting = refs.values();
	let done = 0;
	const work = async () => {
		for (const { picture, ...ref } of waiting) {
			result[await saveDesign(db, store, ref, () => readBundlePicture(picture))] += 1;
			onProgress?.(++done);
		}
	};
	await Promise.all(Array.from({ length: AT_ONCE }, work));
	return result;
}
