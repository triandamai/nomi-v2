import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const KEPT_SECONDS = 300;
const isJpeg = (bytes: Uint8Array) => bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff;

export const GET: RequestHandler = async (event) => {
	const parts = event.params.path.split('/');
	if (!event.params.path.endsWith('.jpg') || parts.includes('..')) return new Response(null, { status: 404 });
	const file = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/files/${parts.map(encodeURIComponent).join('/')}`);
	const bytes = file.ok ? new Uint8Array(await file.arrayBuffer()) : null;
	if (!bytes || !isJpeg(bytes)) return new Response(null, { status: 404 });
	return new Response(bytes, { headers: { 'content-type': 'image/jpeg', 'cache-control': `private, max-age=${KEPT_SECONDS}`, 'x-content-type-options': 'nosniff' } });
};
