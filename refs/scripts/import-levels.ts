import { readFileSync } from 'node:fs';
import { closeDb, ensureReady, sql } from '../src/server/db.ts';
import { importLevels, type Level } from '../src/server/levels.ts';

const [levelsPath] = process.argv.slice(2);
if (!levelsPath) throw new Error('Usage: npm run import-levels -- <levels.jsonl>');

const levels = readFileSync(levelsPath, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line) as Level);
await ensureReady();
const { written, unknown } = await importLevels(sql(), levels);
await closeDb();
console.log(`Wrote ${written} levels, ${unknown} designs are not in the library.`);
