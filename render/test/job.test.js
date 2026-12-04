import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { parseJob, writeFiles, JobError } from '../src/job.js';

const deck = { kind: 'deck-pdf', title: 'Pitch', files: [{ path: 'index.html', content: '<h1>Hi</h1>' }] };

test('a job names what to make and brings its files', () => {
	const job = parseJob(deck);
	assert.equal(job.kind, 'deck-pdf');
	assert.equal(job.title, 'Pitch');
	assert.deepEqual(job.files.map((file) => file.path), ['index.html']);
});

test('a job asks for something the service makes', () => {
	assert.throws(() => parseJob({ ...deck, kind: 'gif' }), JobError);
	assert.throws(() => parseJob({ ...deck, files: [] }), /no files/);
});

test('a file stays inside the job: no climbing out, no absolute paths, no odd names', () => {
	for (const path of ['../etc/passwd', '/etc/passwd', 'a/../../b', 'a\\b', '', 'a//b', './x', 'a/\u0000']) {
		assert.throws(() => parseJob({ ...deck, files: [{ path, content: 'x' }] }), JobError, path);
	}
});

test('base64 files come back as their bytes', () => {
	const job = parseJob({ ...deck, files: [...deck.files, { path: 'logo.png', content: Buffer.from([1, 2, 3]).toString('base64'), encoding: 'base64' }] });
	assert.deepEqual([...job.files[1].bytes], [1, 2, 3]);
});

test('a job too large for the service is refused', () => {
	const big = 'x'.repeat(1024 * 1024);
	const files = Array.from({ length: 70 }, (_, i) => ({ path: `f${i}.txt`, content: big }));
	assert.throws(() => parseJob({ ...deck, files }), /too large/);
});

test('a video brings only its own Rust modules and its media, never the build files', () => {
	const video = { kind: 'video-mp4', files: [{ path: 'src/lib.rs', content: 'fn x() {}' }, { path: 'media/font.ttf', content: 'AA==', encoding: 'base64' }] };
	assert.equal(parseJob(video).files.length, 2);
	for (const path of ['Cargo.toml', 'build.rs', 'src/main.rs', '.cargo/config.toml', 'src/lib.txt', 'rust-toolchain.toml']) {
		assert.throws(() => parseJob({ ...video, files: [...video.files, { path, content: '' }] }), JobError, path);
	}
	assert.throws(() => parseJob({ ...video, files: [{ path: 'media/a.png', content: 'AA==', encoding: 'base64' }] }), /src\/lib\.rs/);
});

test('the files are written under the job folder', async () => {
	const dir = await mkdtemp(join(tmpdir(), 'render-test-'));
	try {
		await writeFiles(dir, parseJob({ ...deck, files: [{ path: 'index.html', content: 'a' }, { path: 'assets/x.css', content: 'b' }] }).files);
		assert.equal(await readFile(join(dir, 'assets/x.css'), 'utf8'), 'b');
	} finally {
		await rm(dir, { recursive: true, force: true });
	}
});
