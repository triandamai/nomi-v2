import { readFileSync } from 'node:fs';
import { parseArgs } from 'node:util';
import type { FolderRow } from '../src/server/folders.ts';
import type { BundleRef } from '../src/server/import-refs.ts';
import type { Level } from '../src/server/levels.ts';
import type { SavedNote } from '../src/server/notes.ts';
import { sendLibrary } from './send-library.ts';

const { positionals, values } = parseArgs({ allowPositionals: true, options: { folders: { type: 'string' } } });
const [bundlePath, notesPath, levelsPath] = positionals;
const { REFS_SITE: site = 'https://refs.nomi.build', REFS_FILL_KEY: key } = process.env;
if (!bundlePath && !values.folders) throw new Error('Usage: npm run fill -- [bundle.json] [notes.jsonl] [levels.jsonl] [--folders folders.jsonl]');
if (!key) throw new Error('REFS_FILL_KEY is empty. An admin makes the key on the People page.');

const rowsIn = <Row>(path?: string) => (path ? readFileSync(path, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line) as Row) : []);
const designs: BundleRef[] = bundlePath ? JSON.parse(readFileSync(bundlePath, 'utf8')) : [];

const filled = await sendLibrary({ site, key }, { designs, notes: rowsIn<SavedNote>(notesPath), levels: rowsIn<Level>(levelsPath), folders: rowsIn<FolderRow>(values.folders) }, (done) => {
	if (done % 100 === 0) console.log(`${done} of ${designs.length}`);
});
console.log(`Designs: added ${filled.designs.added}, updated ${filled.designs.updated}, kept ${filled.designs.kept} the team has edited.`);
console.log(`Notes: wrote ${filled.notes.written}, kept ${filled.notes.kept} that a person corrected, ${filled.notes.unknown} without a design.`);
console.log(`Levels: wrote ${filled.levels.written}, ${filled.levels.unknown} without a design.`);
console.log(`Styles: wrote ${filled.folders.written}, kept ${filled.folders.kept} that a person moved, ${filled.folders.unknown} without a design.`);
