import { json } from '@sveltejs/kit';
import { deleteProjectFile, projectFile, saveProjectFile } from '$lib/server/workspace';
import { highlightLines } from '$lib/server/codeTokens';
import type { RequestHandler } from './$types';

const validPath = (path: string) => Boolean(path && !path.includes('..') && !path.startsWith('/') && !path.endsWith('/'));

/**
 * One of the project's files (`?path=`), for the code editor. A text file comes with its lines
 * highlighted (`lines`), unless the browser colours it itself (`&plain=1`), as the workspace does:
 * a large file takes seconds of CPU, more than a Cloudflare Worker may use on a request.
 */
export const GET: RequestHandler = async (event) => {
	const path = event.url.searchParams.get('path') ?? '';
	if (!validPath(path)) return json({ error: 'path', status: 400 }, { status: 400 });
	const file = await projectFile(event, event.params.id, path);
	if ('error' in file) return json(file, { status: file.status });
	if (file.binary || typeof file.content !== 'string') return json(file);
	if (event.url.searchParams.has('plain')) return json(file);
	return json({ ...file, lines: await highlightLines(file.content, path) });
};

/** Creates or updates a project file and returns its freshly highlighted lines. */
export const PUT: RequestHandler = async (event) => {
	const body = (await event.request.json().catch(() => null)) as { path?: unknown; content?: unknown; encoding?: unknown; plain?: unknown } | null;
	const path = typeof body?.path === 'string' ? body.path.trim() : '';
	const content = typeof body?.content === 'string' ? body.content : null;
	const encoding = body?.encoding === 'base64' ? 'base64' : undefined;
	if (!validPath(path) || content === null) return json({ error: 'path and content are required', status: 400 }, { status: 400 });
	const saved = await saveProjectFile(event, event.params.id, path, content, encoding);
	if (!saved.ok) return json({ error: saved.message, status: saved.status }, { status: saved.status });
	const lines = encoding || body?.plain === true ? undefined : await highlightLines(content, path);
	return json({ ok: true, path, content: encoding ? undefined : content, lines });
};

/** Deletes a project file (`?path=`). */
export const DELETE: RequestHandler = async (event) => {
	const path = (event.url.searchParams.get('path') ?? '').trim();
	if (!validPath(path)) return json({ error: 'path', status: 400 }, { status: 400 });
	const removed = await deleteProjectFile(event, event.params.id, path);
	if (!removed.ok) return json({ error: removed.message, status: removed.status }, { status: removed.status });
	return json({ ok: true, path });
};
