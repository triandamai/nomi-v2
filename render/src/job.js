// What a render job is: the thing to make and the files it's made from. Everything here is checked
// before a byte reaches the disk, because the files come from what Sora wrote.
import { mkdir, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

export const KINDS = ['deck-pdf', 'deck-pptx', 'video-mp4'];
/** The most a job may bring, all files together. */
export const MAX_JOB_BYTES = 64 * 1024 * 1024;
const MAX_FILES = 400;

export class JobError extends Error {}

// A plain relative path: segments of letters, digits, dot, dash, underscore and space, none of them
// `.` or `..`. No backslashes, no empty segments, no control characters.
const SEGMENT = /^[\w\-. ]+$/u;
function safePath(path) {
	if (typeof path !== 'string' || !path || path.length > 200) return false;
	return path.split('/').every((part) => SEGMENT.test(part) && part !== '.' && part !== '..');
}

// A video is its own Rust modules (src/, never main.rs: the command line is the service's) and its
// media. Cargo.toml, build.rs and toolchain files are the service's, so a video can't add a crate,
// run a build script or pick its compiler.
function videoPath(path) {
	if (path.startsWith('media/')) return true;
	return path.startsWith('src/') && path.endsWith('.rs') && path !== 'src/main.rs';
}

/** The job a request asks for, or a JobError saying what's wrong with it. */
export function parseJob(body) {
	if (!body || typeof body !== 'object') throw new JobError('the job is not an object');
	const { kind, title = '', files } = body;
	if (!KINDS.includes(kind)) throw new JobError(`kind is one of ${KINDS.join(', ')}`);
	if (!Array.isArray(files) || files.length === 0) throw new JobError('the job has no files');
	if (files.length > MAX_FILES) throw new JobError(`a job has at most ${MAX_FILES} files`);
	let total = 0;
	const seen = new Set();
	const parsed = files.map((file) => {
		if (!file || !safePath(file.path)) throw new JobError(`not a path the job can use: ${JSON.stringify(file?.path ?? null)}`);
		if (seen.has(file.path)) throw new JobError(`${file.path} is in the job twice`);
		seen.add(file.path);
		if (kind === 'video-mp4' && !videoPath(file.path)) throw new JobError(`a video brings src/*.rs and media/ only, not ${file.path}`);
		if (typeof file.content !== 'string') throw new JobError(`${file.path} has no content`);
		const bytes = file.encoding === 'base64' ? Buffer.from(file.content, 'base64') : Buffer.from(file.content, 'utf8');
		total += bytes.length;
		if (total > MAX_JOB_BYTES) throw new JobError('the job is too large');
		return { path: file.path, bytes };
	});
	if (kind === 'video-mp4' && !seen.has('src/lib.rs')) throw new JobError('a video needs src/lib.rs');
	if (kind !== 'video-mp4' && !seen.has('index.html')) throw new JobError('a deck needs index.html');
	return { kind, title: String(title).slice(0, 200), files: parsed };
}

/** Writes a job's files under `dir`. */
export async function writeFiles(dir, files) {
	for (const file of files) {
		const target = join(dir, file.path);
		await mkdir(dirname(target), { recursive: true });
		await writeFile(target, file.bytes);
	}
}
