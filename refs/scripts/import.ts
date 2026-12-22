import { readFileSync } from 'node:fs';
import { closeDb, ensureReady, sql } from '../src/server/db.ts';
import { importRefs, type BundleRef } from '../src/server/import-refs.ts';
import { pictureStore } from '../src/server/pictures.ts';

const [bundlePath] = process.argv.slice(2);
if (!bundlePath) throw new Error('Usage: npm run import -- <bundle.json>');

const refs = JSON.parse(readFileSync(bundlePath, 'utf8')) as BundleRef[];
await ensureReady();
const result = await importRefs(sql(), pictureStore(process.env), refs, (done) => {
	if (done % 250 === 0) console.log(`${done} of ${refs.length}`);
});
await closeDb();
console.log(`Added ${result.added}, updated ${result.updated}, kept ${result.kept} the team has edited.`);
