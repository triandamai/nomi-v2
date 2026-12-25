import { readFileSync } from 'node:fs';
import { closeDb, ensureReady, sql } from '../src/server/db.ts';
import { importNotes, type SavedNote } from '../src/server/notes.ts';

const [notesPath] = process.argv.slice(2);
if (!notesPath) throw new Error('Usage: npm run import-notes -- <notes.jsonl>');

const notes = readFileSync(notesPath, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line) as SavedNote);
await ensureReady();
const { written, kept, unknown } = await importNotes(sql(), notes);
await closeDb();
console.log(`Wrote ${written} notes, kept ${kept} that a person corrected, ${unknown} designs are not in the library.`);
