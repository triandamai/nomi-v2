import { isRedirect } from '@sveltejs/kit';
import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';

export type GenUiSourceKind = 'markdown' | 'url' | 'llms_txt';

export type GenUiSourceSummary = {
	id: string;
	name: string;
	kind: GenUiSourceKind;
	source_url: string | null;
	selected: boolean;
	content_bytes: number;
	preview: string;
	fetched_at: string | null;
	created_at: string;
	updated_at: string;
};

export type GenUiSourceDetail = GenUiSourceSummary & {
	content: string;
};

export type GenUiSourceList = {
	sources: GenUiSourceSummary[];
	selected_id: string | null;
	max_sources: number;
	max_content_bytes: number;
};

export type GenUiSourceResult<T> =
	| { ok: true; data: T }
	| { ok: false; status: number; code?: string; message: string };

async function call(event: ApiEvent, path: string, init?: RequestInit): Promise<Response> {
	try {
		return await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

async function sendJson<T>(
	event: ApiEvent,
	path: string,
	method: string,
	body?: unknown,
): Promise<GenUiSourceResult<T>> {
	const response = await call(event, path, {
		method,
		...(body !== undefined && { body: JSON.stringify(body) }),
	});
	if (response.ok) {
		if (response.status === 204) return { ok: true, data: undefined as T };
		return { ok: true, data: (await response.json()) as T };
	}
	const err = await readApiError(response);
	return { ok: false, status: response.status, code: err.code, message: err.message };
}

export async function loadGenUiSources(event: ApiEvent): Promise<GenUiSourceList | null> {
	const response = await call(event, '/api/gen-ui-sources');
	if (!response.ok) return null;
	return (await response.json()) as GenUiSourceList;
}

export const loadGenUiSource = (event: ApiEvent, id: string) =>
	sendJson<GenUiSourceDetail>(event, `/api/gen-ui-sources/${encodeURIComponent(id)}`, 'GET');

export const createGenUiSource = (
	event: ApiEvent,
	payload: {
		name: string;
		kind: GenUiSourceKind;
		content?: string;
		source_url?: string;
		select?: boolean;
	},
) => sendJson<GenUiSourceDetail>(event, '/api/gen-ui-sources', 'POST', payload);

export const updateGenUiSource = (
	event: ApiEvent,
	id: string,
	payload: { name?: string; content?: string; source_url?: string },
) => sendJson<GenUiSourceDetail>(event, `/api/gen-ui-sources/${encodeURIComponent(id)}`, 'PUT', payload);

export const refreshGenUiSource = (event: ApiEvent, id: string) =>
	sendJson<GenUiSourceDetail>(event, `/api/gen-ui-sources/${encodeURIComponent(id)}/refresh`, 'POST');

export const selectGenUiSource = (event: ApiEvent, sourceId: string | null) =>
	sendJson<{ selected_id: string | null }>(event, '/api/gen-ui-sources/selected', 'PUT', {
		source_id: sourceId,
	});

export const deleteGenUiSource = (event: ApiEvent, id: string) =>
	sendJson<void>(event, `/api/gen-ui-sources/${encodeURIComponent(id)}`, 'DELETE');
