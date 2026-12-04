// Nomi's render service: makes the files people export from what Sora made (a deck's PDF or
// PowerPoint, a video's MP4). Only the backend calls it, with RENDER_TOKEN; it has no network of its
// own and keeps nothing: each job's files go once the job is done.
//
//   POST /render  { kind: deck-pdf | deck-pptx | video-mp4, title?, files: [{ path, content, encoding? }] }
//                 → 200 the file · 400 { error } · 401 · 413 · 422 { error, log }
//   GET  /health  → 200 { ok: true }
import http from 'node:http';
import { timingSafeEqual } from 'node:crypto';
import { pathToFileURL } from 'node:url';
import { JobError, MAX_JOB_BYTES, parseJob } from './job.js';
import { RenderError } from './run.js';

// Base64 grows a file by a third; the JSON around it is small.
const MAX_BODY_BYTES = Math.ceil(MAX_JOB_BYTES * 1.4) + 1024 * 1024;

function authorized(header, token) {
	const given = Buffer.from(String(header ?? ''));
	const wanted = Buffer.from(`Bearer ${token}`);
	return given.length === wanted.length && timingSafeEqual(given, wanted);
}

function readBody(request) {
	return new Promise((resolve, reject) => {
		const chunks = [];
		let size = 0;
		request.on('data', (chunk) => {
			size += chunk.length;
			if (size > MAX_BODY_BYTES) {
				reject(Object.assign(new Error('too large'), { status: 413 }));
				request.destroy();
				return;
			}
			chunks.push(chunk);
		});
		request.on('end', () => resolve(Buffer.concat(chunks)));
		request.on('error', reject);
	});
}

const json = (response, status, body) => {
	response.writeHead(status, { 'content-type': 'application/json' });
	response.end(JSON.stringify(body));
};

/** The service, rendering with `render` (one job at a time) and answering only `token`. */
export function createServer({ token, render }) {
	if (!token) throw new Error('RENDER_TOKEN is required');
	let line = Promise.resolve();
	const oneAtATime = (job) => {
		const turn = line.then(() => render(job));
		line = turn.catch(() => {});
		return turn;
	};

	return http.createServer(async (request, response) => {
		const { pathname } = new URL(request.url ?? '/', 'http://render');
		if (request.method === 'GET' && pathname === '/health') return json(response, 200, { ok: true });
		if (request.method !== 'POST' || pathname !== '/render') return json(response, 404, { error: 'not found' });
		if (!authorized(request.headers.authorization, token)) return json(response, 401, { error: 'unauthorized' });
		try {
			let body;
			try {
				body = JSON.parse((await readBody(request)).toString('utf8'));
			} catch (error) {
				if (error.status === 413) return json(response, 413, { error: 'the job is too large' });
				return json(response, 400, { error: 'the job is not JSON' });
			}
			const job = parseJob(body);
			const made = await oneAtATime(job);
			response.writeHead(200, { 'content-type': made.contentType, 'content-length': made.bytes.length });
			response.end(made.bytes);
		} catch (error) {
			if (error instanceof JobError) return json(response, 400, { error: error.message });
			if (error instanceof RenderError) return json(response, 422, { error: error.message, log: error.log });
			console.error('render failed', error);
			return json(response, 500, { error: 'the render service failed' });
		}
	});
}

// Started as `node src/server.js`.
if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
	const { renderJob } = await import('./render.js');
	const port = Number(process.env.PORT || 3000);
	createServer({ token: process.env.RENDER_TOKEN, render: renderJob }).listen(port, process.env.HOST || '0.0.0.0', () => console.log(`render service on ${port}`));
}
