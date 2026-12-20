import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { searchSoraMoodboard } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

function parseLimit(raw: unknown): number | undefined {
	if (raw === null || raw === undefined || raw === '') return undefined;
	const num = Number(raw);
	if (!Number.isFinite(num)) return undefined;
	return Math.max(1, Math.min(50, Math.round(num)));
}

function parseMode(raw: unknown): string | null {
	if (typeof raw !== 'string') return null;
	const clean = raw.trim().toLowerCase();
	return clean === 'dark' || clean === 'light' ? clean : null;
}

function parseDiscovery(raw: unknown): boolean | undefined {
	if (raw === undefined || raw === null || raw === '') return undefined;
	if (typeof raw === 'boolean') return raw;
	const clean = String(raw).trim().toLowerCase();
	if (clean === '0' || clean === 'false' || clean === 'no') return false;
	if (clean === '1' || clean === 'true' || clean === 'yes') return true;
	return undefined;
}

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const prompt = (url.searchParams.get('prompt') ?? url.searchParams.get('q') ?? '').trim();
	const mode = parseMode(url.searchParams.get('mode'));
	const vertical = url.searchParams.get('vertical')?.trim() || null;
	const targetColor = (url.searchParams.get('target_color') ?? url.searchParams.get('color') ?? '').trim() || null;
	const similarTo = url.searchParams.get('similar_to')?.trim() || null;
	const limit = parseLimit(url.searchParams.get('limit'));
	const includeDiscovery = parseDiscovery(url.searchParams.get('discovery'));

	const result = await searchSoraMoodboard({
		prompt,
		mode,
		vertical,
		targetColor,
		similarTo,
		limit,
		includeDiscovery,
	});
	return json(result);
};

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const payload = await body(request);
	const prompt =
		(typeof payload.prompt === 'string' && payload.prompt.trim()) ||
		(typeof payload.query === 'string' && payload.query.trim()) ||
		'';
	const mode = parseMode(payload.mode);
	const vertical = typeof payload.vertical === 'string' ? payload.vertical.trim() || null : null;
	const targetColor =
		typeof payload.target_color === 'string' && payload.target_color.trim()
			? payload.target_color.trim()
			: typeof payload.color === 'string' && payload.color.trim()
				? payload.color.trim()
				: null;
	const similarTo = typeof payload.similar_to === 'string' ? payload.similar_to.trim() || null : null;
	const limit = parseLimit(payload.limit);
	const includeDiscovery = parseDiscovery(payload.include_discovery ?? payload.discovery);

	const result = await searchSoraMoodboard({
		prompt,
		mode,
		vertical,
		targetColor,
		similarTo,
		limit,
		includeDiscovery,
	});
	return json(result);
};
