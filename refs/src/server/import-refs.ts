import { createHash } from 'node:crypto';
import type postgres from 'postgres';
import { isWebAddress, labelProblem, type RefLabels } from '../lib/ref-labels.ts';
import { pictureKey, type PictureStore } from './pictures.ts';
import { preparePicture } from './prepare-picture.ts';

const AT_ONCE = 6;

export type BundleRef = RefLabels & {
	id: string;
	title: string;
	maker: string;
	sourceUrl: string | null;
	foundIn: string[];
	take: string;
	skip: string;
	picture: string | null;
};

export type ImportResult = { added: number; updated: number; kept: number };

function problemWith(ref: BundleRef): string | null {
	if (!ref.title.trim()) return 'It has no title.';
	if (ref.sourceUrl !== null && !isWebAddress(ref.sourceUrl)) return `"${ref.sourceUrl}" is not a web address.`;
	return labelProblem(ref);
}

function checkBundle(refs: BundleRef[]): void {
	const seen = new Set<string>();
	for (const ref of refs) {
		pictureKey(ref.id, 'small');
		if (seen.has(ref.id)) throw new Error(`${ref.id} is in the bundle more than once.`);
		seen.add(ref.id);
		const problem = problemWith(ref);
		if (problem) throw new Error(`${ref.id}: ${problem}`);
	}
}

const hashOf = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex').slice(0, 24);

async function savePicture(store: PictureStore, id: string, source: string) {
	const { small, large, width, height, palette } = await preparePicture(source);
	await Promise.all([store.save(pictureKey(id, 'small'), small), store.save(pictureKey(id, 'large'), large)]);
	return { picture_width: width, picture_height: height, picture_tag: hashOf(large), palette };
}

async function importOne(db: postgres.Sql, store: PictureStore, ref: BundleRef): Promise<keyof ImportResult> {
	const [existing] = await db<{ edited: boolean }[]>`SELECT edited_at IS NOT NULL AS edited FROM refs WHERE id = ${ref.id}`;
	if (existing?.edited) return 'kept';
	const { sourceUrl, foundIn, picture, ...plain } = ref;
	const saved = picture ? await savePicture(store, ref.id, picture) : { picture_width: null, picture_height: null, picture_tag: null, palette: [] as string[] };
	const row = { ...plain, source_url: sourceUrl, found_in: foundIn, ...saved };
	const [written] = await db`
		INSERT INTO refs ${db(row)}
		ON CONFLICT (id) DO UPDATE SET ${db(row)} WHERE refs.edited_at IS NULL
		RETURNING id`;
	if (!written) return 'kept';
	return existing ? 'updated' : 'added';
}

export async function importRefs(db: postgres.Sql, store: PictureStore, refs: BundleRef[], onProgress?: (done: number) => void): Promise<ImportResult> {
	checkBundle(refs);
	const result: ImportResult = { added: 0, updated: 0, kept: 0 };
	const waiting = refs.values();
	let done = 0;
	const work = async () => {
		for (const ref of waiting) {
			result[await importOne(db, store, ref)] += 1;
			onProgress?.(++done);
		}
	};
	await Promise.all(Array.from({ length: AT_ONCE }, work));
	return result;
}
