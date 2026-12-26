import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import { setTimeout as wait } from 'node:timers/promises';
import { parseArgs } from 'node:util';
import { askForNote, type Ask } from '../src/server/ask-for-note.ts';
import { closeDb, ensureReady, sql } from '../src/server/db.ts';
import { pictureKey, pictureStore } from '../src/server/pictures.ts';

const AT_ONCE = 24;
const MOST_CALLS = 4;
const LONGEST_ANSWER = 1200;
const ANSWERS_WITHIN = 90_000;

const { positionals, values } = parseArgs({ allowPositionals: true, options: { kind: { type: 'string', default: 'app,dashboard,website' }, limit: { type: 'string' } } });
const [notesPath] = positionals;
const { NOTES_LLM_URL: address, NOTES_LLM_KEY: key, NOTES_LLM_MODEL: model, NOTES_LLM_EFFORT: effort } = process.env;
if (!notesPath || !address || !key || !model) throw new Error('Usage: npm run write-notes -- <notes.jsonl> [--kind app,website] [--limit 30], with NOTES_LLM_URL, NOTES_LLM_KEY and NOTES_LLM_MODEL.');

const spent = { read: 0, written: 0 };

const ask: Ask = async (messages) => {
	for (let call = 1; ; call += 1) {
		const response = await fetch(`${address.replace(/\/$/, '')}/chat/completions`, {
			method: 'POST',
			signal: AbortSignal.timeout(ANSWERS_WITHIN),
			headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' },
			body: JSON.stringify({ model, messages, max_tokens: LONGEST_ANSWER, ...(effort && { reasoning_effort: effort }) }),
		}).catch(() => null);
		if (response?.ok) {
			const { choices, usage } = await response.json();
			spent.read += usage?.prompt_tokens ?? 0;
			spent.written += usage?.completion_tokens ?? 0;
			return choices?.[0]?.message?.content ?? '';
		}
		const isWorthAnotherCall = !response || response.status === 429 || response.status >= 500;
		if (!isWorthAnotherCall || call === MOST_CALLS) throw new Error(`The model answered ${response?.status ?? 'nothing'}.`);
		await wait(2000 * 2 ** call);
	}
};

const done = existsSync(notesPath) ? readFileSync(notesPath, 'utf8').split('\n').filter(Boolean).map((line): string => JSON.parse(line).id) : [];
const store = pictureStore(process.env);
await ensureReady();
const waiting = await sql()<{ id: string }[]>`
	SELECT id FROM refs WHERE state = 'live' AND picture_tag IS NOT NULL AND note_edited_at IS NULL AND kind = ANY(${values.kind.split(',')}) AND id <> ALL(${done})
	ORDER BY kind, id LIMIT ${values.limit ? Number(values.limit) : null}`;
await closeDb();
console.log(`${waiting.length} designs to look at, ${done.length} already have a note.`);

let written = 0;
const problems: string[] = [];
const designs = waiting.values();
const work = async () => {
	for (const { id } of designs) {
		try {
			const picture = await store.read(pictureKey(id, 'large'));
			if (!picture) throw new Error('Its picture is missing.');
			const note = await askForNote(ask, new Uint8Array(await new Response(picture).arrayBuffer()));
			appendFileSync(notesPath, `${JSON.stringify({ id, ...note })}\n`);
			if (++written % 50 === 0) console.log(`${written} of ${waiting.length}`);
		} catch (problem) {
			problems.push(`${id}: ${problem instanceof Error ? problem.message : problem}`);
		}
	}
};
await Promise.all(Array.from({ length: AT_ONCE }, work));
console.log(`Wrote ${written}, ${problems.length} failed. Read ${spent.read} tokens, wrote ${spent.written}.`);
for (const problem of problems) console.log(problem);
