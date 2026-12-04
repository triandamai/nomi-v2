// One job, start to finish: a fresh folder owned by the job user, its files, the thing it makes, and
// then nothing left behind (no folder, no process).
import { chown, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { writeFiles } from './job.js';
import { deckPdf, deckPptx } from './deck.js';
import { renderVideo } from './video.js';
import { jobUser, killJobProcesses } from './run.js';

async function chownTree(dir, user) {
	const { readdir } = await import('node:fs/promises');
	await chown(dir, user.uid, user.gid);
	for (const entry of await readdir(dir, { withFileTypes: true })) {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) await chownTree(path, user);
		else await chown(path, user.uid, user.gid);
	}
}

/** Makes what `job` asks for: `{ bytes, contentType, extension }`, or throws a RenderError. */
export async function renderJob(job) {
	const dir = await mkdtemp(join(process.env.JOBS_DIR || tmpdir(), 'job-'));
	const user = jobUser();
	try {
		const files = job.kind === 'video-mp4' ? [] : job.files;
		await writeFiles(dir, files);
		if (user) await chownTree(dir, user);
		if (job.kind === 'deck-pdf') return await deckPdf(dir);
		if (job.kind === 'deck-pptx') return await deckPptx(dir, job.title);
		return await renderVideo(job, dir);
	} finally {
		await killJobProcesses(user);
		await rm(dir, { recursive: true, force: true });
	}
}
