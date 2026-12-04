import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from '../src/server.js';

let server;
let base;
const calls = [];
before(async () => {
	server = createServer({
		token: 'render-secret',
		render: async (job) => {
			calls.push(job.kind);
			if (job.title === 'fail') {
				const { RenderError } = await import('../src/run.js');
				throw new RenderError('the video’s code didn’t compile', 'error[E0425]: cannot find value');
			}
			await new Promise((done) => setTimeout(done, 50));
			return { bytes: Buffer.from('%PDF-1.7'), contentType: 'application/pdf', extension: 'pdf' };
		},
	});
	await new Promise((done) => server.listen(0, '127.0.0.1', done));
	base = `http://127.0.0.1:${server.address().port}`;
});
after(() => server.close());

const job = (title = 'Pitch') => JSON.stringify({ kind: 'deck-pdf', title, files: [{ path: 'index.html', content: '<p>' }] });
const post = (body, token = 'render-secret') => fetch(`${base}/render`, { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` }, body });

test('the service says it’s up', async () => {
	const response = await fetch(`${base}/health`);
	assert.equal(response.status, 200);
	assert.deepEqual(await response.json(), { ok: true });
});

test('a job without the service’s token is refused', async () => {
	assert.equal((await post(job(), 'wrong')).status, 401);
	assert.equal((await fetch(`${base}/render`, { method: 'POST', body: job() })).status, 401);
});

test('a job comes back as the file it made', async () => {
	const response = await post(job());
	assert.equal(response.status, 200);
	assert.equal(response.headers.get('content-type'), 'application/pdf');
	assert.equal(await response.text(), '%PDF-1.7');
});

test('a job that isn’t one says what’s wrong', async () => {
	const response = await post(JSON.stringify({ kind: 'gif', files: [] }));
	assert.equal(response.status, 400);
	assert.match((await response.json()).error, /kind/);
	assert.equal((await post('{not json')).status, 400);
});

test('a job that fails says why, with the program’s own words', async () => {
	const response = await post(job('fail'));
	assert.equal(response.status, 422);
	assert.deepEqual(await response.json(), { error: 'the video’s code didn’t compile', log: 'error[E0425]: cannot find value' });
});

test('jobs run one at a time', async () => {
	calls.length = 0;
	const started = Date.now();
	await Promise.all([post(job()), post(job()), post(job())]);
	assert.ok(Date.now() - started >= 140, 'three 50 ms jobs one after another');
	assert.equal(calls.length, 3);
});

test('anything else isn’t there', async () => {
	assert.equal((await fetch(`${base}/render`)).status, 404);
	assert.equal((await fetch(`${base}/nope`)).status, 404);
});
