import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { judge } from './judge.mjs';
import { startSlowModel } from './slow-llm.mjs';

const TOOLS = ['write_file', 'update_todos', 'build_ready'].map((name) => ({ type: 'function', function: { name } }));
let model;

before(async () => {
	model = await startSlowModel({ firstWordMs: 60, wordsPerSecond: 400, wordsPerPage: 80 });
});
after(() => model.close());

async function ask(messages, { tools = TOOLS } = {}) {
	const started = performance.now();
	const response = await fetch(`${model.url}/v1/chat/completions`, { method: 'POST', body: JSON.stringify({ stream: true, tools, messages }) });
	if (!response.ok) return { status: response.status };
	const chunks = [];
	let firstWordMs = null;
	for await (const chunk of response.body) {
		firstWordMs ??= performance.now() - started;
		chunks.push(Buffer.from(chunk).toString());
	}
	const events = chunks.join('').split('\n\n').filter((line) => line.startsWith('data: {')).map((line) => JSON.parse(line.slice(6)));
	const calls = events.flatMap((event) => event.choices[0]?.delta?.tool_calls ?? []);
	return { status: 200, firstWordMs, ms: performance.now() - started, tool: calls.find((call) => call.function.name)?.function.name ?? null, input: calls.map((call) => call.function.arguments ?? '').join(''), usage: events.at(-1).usage };
}

const asked = (done) => [{ role: 'user', content: 'Buat kasir kopi' }, ...Array.from({ length: done }, () => ({ role: 'tool', content: 'ok' }))];

test('it thinks first, then writes a page at the speed of a real model', async () => {
	const written = await ask(asked(1));
	assert.equal(written.tool, 'write_file');
	assert.ok(written.firstWordMs >= 55, `the first word came after ${written.firstWordMs} ms`);
	assert.ok(written.ms >= 60 + (80 / 400) * 1000 * 0.8, `80 words took ${written.ms} ms`);
	assert.match(JSON.parse(written.input).content, /<html/);
	assert.ok(written.usage.completion_tokens >= 80);
});

test('it goes on from what is already done, so a build another server took over finishes', async () => {
	const tools = [];
	for (let done = 0; done < 7; done += 1) tools.push((await ask(asked(done))).tool);
	assert.deepEqual(tools, ['update_todos', 'write_file', 'write_file', 'write_file', 'update_todos', 'build_ready', null]);
});

test('it refuses every call while it is blocked, and answers again after', async () => {
	model.block(150);
	assert.equal((await ask(asked(0))).status, 429);
	await new Promise((done) => setTimeout(done, 170));
	assert.equal((await ask(asked(0))).status, 200);
	assert.equal(model.stats().refused, 1);
});

const finished = { agents: 2, builds: [{ id: 'a', seconds: 80 }, { id: 'b', seconds: 95 }], opens: Array.from({ length: 20 }, () => 120), atOnce: 2, killed: true, refused: 3 };

test('a run passes when every build finished and pages opened in under a second', () => {
	assert.deepEqual(judge(finished), []);
});

test('a run says what went wrong', () => {
	const problems = judge({ ...finished, builds: [{ id: 'a', seconds: 80 }, { id: 'b', seconds: null }], opens: Array.from({ length: 20 }, () => 1400), atOnce: 1, killed: false, refused: 0 });
	assert.deepEqual(problems, [
		'1 of 2 builds did not finish: b',
		'pages opened in 1400 ms (95 of 100), over 1000 ms',
		'only 1 of 2 agents worked at the same time',
		'no server was killed',
		'the provider never refused a call',
	]);
});
