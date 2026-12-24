import { isRedirect } from '@sveltejs/kit';
import type { ConnectionsOverview, GithubStatus } from '$lib/adapters/api';
import {
	DEFAULT_RECOMMENDED_DESIGN_MCP,
	type CatalogApp,
	type McpServer,
	type McpServersPayload,
	type RecommendedMcpServer,
} from '$lib/settings/mcpConnections';
import type { AppCategory, BrowsedApp, MyApp } from '$lib/settings/apps';
import { apiFetch, type ApiEvent } from './api';
import type { Outcome } from './chat';

// Settings › Connections' calls to the backend, as the person: what's connected, starting Google
// or GitHub (each answers with where the person signs in), finishing it when they come back, a
// GitHub token or a Hevy key, and disconnecting. Logic and API use from the old app
// (frontend/src/routes/(app)/connections).

/** Where GitHub sends the person back to (a chat that asked for it), kept while they're away. */
export const GITHUB_BACK_COOKIE = 'nm_github_back';

/** `code` is the backend's reason ("key_rejected"), `message` its words. */
export type Sent<T> = { ok: true; data: T } | { ok: false; status: number; code?: string; message: string };

async function call(event: ApiEvent, path: string, init?: RequestInit): Promise<Response> {
	try {
		return await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

export async function read<T>(event: ApiEvent, path: string): Promise<T | null> {
	const response = await call(event, path);
	return response.ok ? ((await response.json()) as T) : null;
}

export async function send<T>(event: ApiEvent, path: string, method: string, body?: unknown): Promise<Sent<T>> {
	const response = await call(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
	const text = await response.text();
	let parsed: unknown = null;
	try {
		parsed = text ? JSON.parse(text) : null;
	} catch {
		parsed = null;
	}
	if (!response.ok) {
		const said = (parsed ?? {}) as { error?: unknown; detail?: unknown };
		const code = typeof said.error === 'string' && /^[a-z_]+$/.test(said.error) ? said.error : undefined;
		const message = typeof said.detail === 'string' && said.detail ? said.detail : typeof said.error === 'string' && !code ? said.error : parsed ? '' : text.trim().slice(0, 200);
		return { ok: false, status: response.status, ...(code && { code }), message };
	}
	return { ok: true, data: parsed as T };
}

export async function loadConnections(event: ApiEvent): Promise<{ overview: ConnectionsOverview | null; github: GithubStatus | null }> {
	const [overview, github] = await Promise.all([read<ConnectionsOverview>(event, '/api/connections'), read<GithubStatus>(event, '/api/connections/github')]);
	return { overview, github };
}

/** Google comes back to the app at `origin` (this one). */
export const startGoogle = (event: ApiEvent, services: string[], resume: string | null, origin: string) =>
	send<{ url: string }>(event, '/api/connections/google/start', 'POST', { services, resume_session_id: resume, origin });
export const finishGoogle = (event: ApiEvent, code: string, state: string) =>
	send<{ email: string; services: string[]; resume_session_id: string | null }>(event, '/api/connections/google/callback', 'POST', { code, state });
export const disconnectGoogle = (event: ApiEvent) => send<void>(event, '/api/connections/google', 'DELETE');

export const startGithub = (event: ApiEvent) => send<{ url: string }>(event, '/api/connections/github/start', 'POST');
export const finishGithub = (event: ApiEvent, code: string, state: string) => send<GithubStatus>(event, '/api/connections/github/callback', 'POST', { code, state });
export const githubToken = (event: ApiEvent, token: string) => send<GithubStatus>(event, '/api/connections/github', 'PUT', { token });
export const disconnectGithub = (event: ApiEvent) => send<void>(event, '/api/connections/github', 'DELETE');

export const connectHevy = (event: ApiEvent, apiKey: string) => send<unknown>(event, '/api/connections/hevy', 'PUT', { api_key: apiKey });
export const disconnectHevy = (event: ApiEvent) => send<void>(event, '/api/connections/hevy', 'DELETE');

export async function loadMcpServers(event: ApiEvent): Promise<McpServersPayload> {
	const raw = await read<Partial<McpServersPayload>>(event, '/api/connections/mcp');
	const servers = Array.isArray(raw?.servers) ? raw.servers : [];
	const recommended = Array.isArray(raw?.recommended) && raw.recommended.length ? raw.recommended : DEFAULT_RECOMMENDED_DESIGN_MCP;
	const callable = typeof raw?.callable === 'boolean' ? raw.callable : true;
	return { servers: servers as McpServer[], recommended: recommended as RecommendedMcpServer[], callable };
}

export async function loadConnectionsCatalog(event: ApiEvent): Promise<CatalogApp[]> {
	const raw = await read<unknown>(event, '/api/connections/catalog');
	return Array.isArray(raw) ? (raw as CatalogApp[]) : [];
}

export const startMcpOAuth = (event: ApiEvent, name: string, url: string, origin: string) =>
	send<{ url: string }>(event, '/api/connections/mcp/oauth/start', 'POST', { name, url, origin });
export const finishMcpOAuth = (event: ApiEvent, code: string, state: string) =>
	send<McpServer>(event, '/api/connections/mcp/oauth/callback', 'POST', { code, state });
export const addMcpServer = (event: ApiEvent, name: string, url: string) =>
	send<McpServer>(event, '/api/connections/mcp', 'POST', { name, url });
export const removeMcpServer = (event: ApiEvent, id: string) =>
	send<void>(event, `/api/connections/mcp/${encodeURIComponent(id)}`, 'DELETE');

export type AppPage = { set_up: boolean; apps: BrowsedApp[]; total: number; categories: AppCategory[] };

export const EMPTY_APPS: AppPage = { set_up: false, apps: [], total: 0, categories: [] };

export async function browseApps(event: ApiEvent, asked: { q?: string; category?: string; offset?: number }, limit: number): Promise<AppPage> {
	const query = new URLSearchParams({ limit: String(limit), offset: String(asked.offset ?? 0) });
	if (asked.q) query.set('q', asked.q);
	if (asked.category) query.set('category', asked.category);
	return (await read<AppPage>(event, `/api/connections/apps?${query}`)) ?? EMPTY_APPS;
}

export async function myApps(event: ApiEvent): Promise<MyApp[]> {
	return (await read<{ apps: MyApp[] }>(event, '/api/connections/my-apps'))?.apps ?? [];
}

export const connectApp = (event: ApiEvent, slug: string) =>
	send<{ url: string; connection: MyApp }>(event, `/api/connections/apps/${encodeURIComponent(slug)}/connect`, 'POST', {});
export const disconnectApp = (event: ApiEvent, id: string) => send<void>(event, `/api/connections/my-apps/${encodeURIComponent(id)}`, 'DELETE');

export type { Outcome };
