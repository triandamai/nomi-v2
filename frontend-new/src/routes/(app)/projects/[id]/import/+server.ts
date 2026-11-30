import { json } from '@sveltejs/kit';
import { importProjectArchive, importProjectFiles, importProjectGithub, importProjectUrl } from '$lib/server/workspace';
import type { RequestHandler } from './$types';

/**
 * Imports code into the project from uploaded files, a `.zip` archive, a URL, or a GitHub repo.
 */
export const POST: RequestHandler = async (event) => {
	const contentType = (event.request.headers.get('content-type') ?? '').toLowerCase();
	if (contentType.includes('application/zip') || contentType.includes('application/octet-stream')) {
		const buffer = await event.request.arrayBuffer();
		const res = await importProjectArchive(event, event.params.id, buffer);
		return res.ok ? json(res) : json({ error: res.message, status: res.status }, { status: res.status });
	}
	const body = (await event.request.json().catch(() => null)) as Record<string, unknown> | null;
	const mode = typeof body?.mode === 'string' ? body.mode : '';
	if (mode === 'files') {
		const files = Array.isArray(body?.files)
			? body.files.filter(
					(f): f is { path: string; content: string; encoding?: 'base64' } =>
						Boolean(f && typeof f === 'object' && typeof (f as { path?: unknown }).path === 'string' && typeof (f as { content?: unknown }).content === 'string')
				)
			: [];
		if (!files.length) return json({ error: 'Select at least one file to import.', status: 400 }, { status: 400 });
		const res = await importProjectFiles(event, event.params.id, files, body?.finish !== false);
		return res.ok ? json(res) : json({ error: res.message, status: res.status }, { status: res.status });
	}
	if (mode === 'github') {
		const repo = typeof body?.repo === 'string' ? body.repo.trim() : '';
		const ref = typeof body?.ref === 'string' ? body.ref.trim() : undefined;
		if (!repo) return json({ error: 'Enter a GitHub repository (owner/repo or URL).', status: 400 }, { status: 400 });
		const res = await importProjectGithub(event, event.params.id, repo, ref || undefined);
		return res.ok ? json(res) : json({ error: res.message, status: res.status }, { status: res.status });
	}
	if (mode === 'url') {
		const url = typeof body?.url === 'string' ? body.url.trim() : '';
		const path = typeof body?.path === 'string' ? body.path.trim() : undefined;
		if (!url) return json({ error: 'Enter a link to import from.', status: 400 }, { status: 400 });
		const res = await importProjectUrl(event, event.params.id, url, path || undefined);
		return res.ok ? json(res) : json({ error: res.message, status: res.status }, { status: res.status });
	}
	return json({ error: 'Unsupported import mode.', status: 400 }, { status: 400 });
};
