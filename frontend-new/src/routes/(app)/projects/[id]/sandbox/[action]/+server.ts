import { json } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';
import { m } from '$lib/paraglide/messages';
import { loadSandbox, sandboxBeat, sandboxLogs, startSandbox, stopSandbox } from '$lib/server/workspace';
import { previewAddress } from '../../../../../../../ws-proxy/preview-host.js';
import type { RequestHandler } from './$types';

// The workspace's sandbox, from the browser: its status, its logs from an offset, the heartbeat
// that keeps it awake (GET), and starting or stopping it (POST). Nothing else reaches the backend.

export const GET: RequestHandler = async (event) => {
	const { id, action } = event.params;
	if (action === 'status') {
		const status = await loadSandbox(event, id);
		if (!status) return new Response(null, { status: 503 });
		const { preview_grant, ...shown } = status;
		if (!preview_grant) return json(shown);
		const preview_url = previewAddress(id, preview_grant, env.PREVIEW_HOST_SUFFIX);
		return json({ ...shown, preview_url, error: preview_url ? shown.error : m.workspace_preview_no_address() });
	}
	if (action === 'logs') {
		const offset = Number.parseInt(event.url.searchParams.get('offset') ?? '0', 10);
		const logs = await sandboxLogs(event, id, Number.isSafeInteger(offset) && offset > 0 ? offset : 0);
		return logs ? json(logs) : new Response(null, { status: 503 });
	}
	if (action === 'beat') return new Response(null, { status: (await sandboxBeat(event, id)) ? 204 : 503 });
	return new Response(null, { status: 404 });
};

export const POST: RequestHandler = async (event) => {
	const { id, action } = event.params;
	if (action !== 'start' && action !== 'stop') return new Response(null, { status: 404 });
	const retry = action === 'start' && (await event.request.json().catch(() => null))?.retry === true;
	const sent = await (action === 'start' ? startSandbox(event, id, retry) : stopSandbox(event, id));
	return sent.ok ? new Response(null, { status: 204 }) : new Response(sent.message, { status: sent.status });
};
