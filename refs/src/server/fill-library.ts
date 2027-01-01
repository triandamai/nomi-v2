import { sql } from './db';
import { checkRef, saveDesign, type PlainRef } from './import-refs';
import { importFolders, type FolderRow } from './folders';
import { importLevels, type Level } from './levels';
import { importNotes, type SavedNote } from './notes';
import { pictureStore } from './pictures';
import { measure, type PreparedPicture } from './prepare-picture';
import { readRow, readRows, WrongRow, type Shape } from './wrong-row';

const DESIGN: Shape = {
	id: 'text',
	title: 'text',
	maker: 'text',
	sourceUrl: 'text or nothing',
	foundIn: 'texts',
	kind: 'text',
	styles: 'texts',
	topics: 'texts',
	moves: 'texts',
	subject: 'text',
	character: 'text',
	take: 'text',
	skip: 'text',
};
const LOOK: Shape = { tag: 'text', palette: 'texts' };
const NOTE: Shape = { id: 'text', readable: 'text', uses: 'texts', note: 'text' };
const LEVEL: Shape = { id: 'text', level: 'whole number', look: 'text' };
const FOLDER: Shape = { id: 'text', folder: 'text' };

type Look = Pick<PreparedPicture, 'tag' | 'palette'>;

const isWebp = (bytes: Uint8Array) => Buffer.from(bytes.subarray(0, 4)).toString() === 'RIFF' && Buffer.from(bytes.subarray(8, 12)).toString() === 'WEBP';

function parse(given: unknown, name: string): unknown {
	try {
		return JSON.parse(String(given));
	} catch {
		throw new WrongRow(`Send the ${name} as JSON.`);
	}
}

async function pictureIn(form: FormData, id: string, given: unknown): Promise<PreparedPicture | null> {
	const files = [form.get('small'), form.get('large')];
	if (files.every((file) => file === null)) return null;
	const [small, large] = await Promise.all(files.map(async (file) => new Uint8Array(file instanceof Blob ? await file.arrayBuffer() : [])));
	const { tag, palette } = readRow<Look>(given, LOOK);
	if (!/^[0-9a-f]{24}$/.test(tag) || !palette.every((colour) => /^#[0-9a-f]{6}$/.test(colour))) throw new WrongRow(`${id}: The colours or the mark of its picture are wrong.`);
	const size = measure(large);
	if (!size || !isWebp(small) || !isWebp(large)) throw new WrongRow(`${id}: Send its picture as WebP, small and large.`);
	return { small, large, ...size, tag, palette };
}

async function takeDesign(request: Request) {
	const form = await request.formData();
	const given = parse(form.get('design') ?? '', 'design');
	const ref = readRow<PlainRef>(given, DESIGN);
	checkRef(ref);
	const picture = await pictureIn(form, ref.id, (given as { look?: unknown }).look);
	return { [await saveDesign(sql(), pictureStore(process.env), ref, async () => picture)]: 1 };
}

export const PARTS: Record<string, (request: Request) => Promise<object>> = {
	designs: takeDesign,
	notes: async (request) => importNotes(sql(), readRows<SavedNote>(parse(await request.text(), 'notes'), NOTE)),
	levels: async (request) => importLevels(sql(), readRows<Level>(parse(await request.text(), 'levels'), LEVEL)),
	folders: async (request) => importFolders(sql(), readRows<FolderRow>(parse(await request.text(), 'folders'), FOLDER)),
};
