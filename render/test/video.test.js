import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { parseJob } from '../src/job.js';
import { renderJob } from '../src/render.js';
import { RenderError } from '../src/run.js';

// Needs the warm fframes project (FFRAMES_WARM): the image has one; elsewhere these are skipped.
const warm = process.env.FFRAMES_WARM;
const skip = warm ? false : 'no warm fframes project (FFRAMES_WARM)';

test('a video Sora wrote becomes an MP4', { skip, timeout: 15 * 60_000 }, async () => {
	const lib = await readFile(join(warm, 'src', 'lib.rs'), 'utf8');
	const out = await renderJob(parseJob({ kind: 'video-mp4', title: 'Pre-order promo', files: [{ path: 'src/lib.rs', content: lib }] }));
	assert.equal(out.contentType, 'video/mp4');
	assert.equal(out.bytes.subarray(4, 8).toString('latin1'), 'ftyp');
	assert.ok(out.bytes.length > 10_000);
});

test('a video whose code doesn’t compile says so, with the compiler’s words', { skip, timeout: 15 * 60_000 }, async () => {
	await assert.rejects(
		renderJob(parseJob({ kind: 'video-mp4', files: [{ path: 'src/lib.rs', content: 'pub fn broken( {' }] })),
		(error) => error instanceof RenderError && /didn’t compile/.test(error.message) && /error/.test(error.log),
	);
});
