import { redirect, type Cookies } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';
import { ACCESS_COOKIE, REFRESH_COOKIE, clearSession, needsRefresh, setSession } from './session';

/** Where someone goes when their sign-in can't be renewed. */
export const SIGN_IN_PATH = '/sign-in';

/** What a server load or action needs to call the backend as the person. */
export type ApiEvent = { fetch: typeof fetch; cookies: Cookies; locals: App.Locals };

const apiBase = () => env.API_URL ?? 'http://localhost:8080';

const SSR_READ_TIMEOUT_MS = 4_000;
const AUTH_REFRESH_TIMEOUT_MS = 5_000;
const FILE_START_TIMEOUT_MS = 60_000;

type FetchOptions = { signedOut?: 'redirect' | 'return'; file?: boolean };

function readTimeoutSignal(init: RequestInit | undefined, timeoutMs: number): AbortSignal | undefined {
	if (init?.signal || timeoutMs <= 0 || typeof AbortSignal?.timeout !== 'function') return init?.signal ?? undefined;
	return AbortSignal.timeout(timeoutMs);
}

export function apiUrl(path: string): string {
	return `${apiBase()}${path}`;
}

/** Whether `url` is a call to the backend API. */
export function isApiRequest(url: string): boolean {
	return url.startsWith(`${apiBase()}/`);
}

async function requestNewAccessToken(event: ApiEvent): Promise<string | null> {
	const refreshToken = event.cookies.get(REFRESH_COOKIE);
	if (!refreshToken) return null;
	const response = await event
		.fetch(apiUrl('/api/auth/refresh'), {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ refresh_token: refreshToken }),
			signal: readTimeoutSignal(undefined, AUTH_REFRESH_TIMEOUT_MS),
		})
		.catch(() => null);
	if (!response?.ok) {
		// A refresh token the API no longer takes is dropped, so it isn't tried on every request.
		if (response?.status === 401) clearSession(event.cookies);
		return null;
	}
	const { access_token } = (await response.json()) as { access_token: string };
	// The refresh token's expiry moved out on the API: the cookies follow.
	setSession(event.cookies, { access_token, refresh_token: refreshToken });
	return access_token;
}

/**
 * A new access token, at most once per request: every load and call in one page request shares
 * the same refresh (a page load makes several calls at once, and each used to refresh on its own).
 */
export function refreshOnce(event: ApiEvent): Promise<string | null> {
	event.locals.refreshing ??= requestNewAccessToken(event).then((token) => {
		event.locals.accessToken = token ?? undefined;
		return token;
	});
	return event.locals.refreshing;
}

/** Signs the person in for this request: their token, renewed first when it's about to expire. */
export async function authenticate(event: ApiEvent): Promise<void> {
	const token = event.cookies.get(ACCESS_COOKIE);
	const canRefresh = Boolean(event.cookies.get(REFRESH_COOKIE));
	event.locals.accessToken = canRefresh && needsRefresh(token) ? ((await refreshOnce(event)) ?? undefined) : token;
}

function withAuth(init: RequestInit | undefined, accessToken: string | undefined, origin?: string): RequestInit {
	const signal = isRead(init) ? readTimeoutSignal(init, SSR_READ_TIMEOUT_MS) : init?.signal;
	const headers = new Headers(init?.headers);
	if (!headers.has('content-type')) headers.set('content-type', 'application/json');
	if (origin && !headers.has('x-app-origin')) headers.set('x-app-origin', origin);
	if (accessToken) headers.set('authorization', `Bearer ${accessToken}`);
	return {
		...init,
		...(signal ? { signal } : {}),
		headers,
	};
}

async function withWholeJson(response: Response): Promise<Response> {
	if (!response.body || !response.headers.get('content-type')?.includes('json')) return response;
	const { status, statusText, headers } = response;
	return new Response(await response.arrayBuffer(), { status, statusText, headers });
}

const isRead = (init: RequestInit | undefined) => ['GET', 'HEAD'].includes((init?.method ?? 'GET').toUpperCase());

const sessionsInRequest = new WeakMap<App.Locals, Promise<Response>>();

async function fetchWithAuthRetry(event: ApiEvent, path: string, init?: RequestInit, options: FetchOptions = {}): Promise<Response> {
	const response = await fetchRenewing(event, path, init, options);
	return isRead(init) ? withWholeJson(response) : response;
}

async function fetchRenewing(event: ApiEvent, path: string, init: RequestInit | undefined, options: FetchOptions): Promise<Response> {
	const sentWith = event.locals.accessToken;
	const origin = (event as { url?: URL }).url?.origin;
	const response = await event.fetch(apiUrl(path), withAuth(init, sentWith, origin));
	if (response.status !== 401) return response;

	const renewed = event.locals.accessToken !== sentWith && event.locals.accessToken ? event.locals.accessToken : await refreshOnce(event);
	if (!renewed) {
		if (options.signedOut === 'return') return response;
		clearSession(event.cookies);
		redirect(303, SIGN_IN_PATH);
	}
	return event.fetch(apiUrl(path), withAuth(init, renewed, origin));
}

async function fetchFile(event: ApiEvent, path: string, init: RequestInit | undefined, options: FetchOptions): Promise<Response> {
	const waiting = new AbortController();
	const timer = setTimeout(() => waiting.abort(new DOMException('The file took too long to start', 'TimeoutError')), FILE_START_TIMEOUT_MS);
	try {
		return await fetchRenewing(event, path, { ...init, signal: waiting.signal }, options);
	} catch (error) {
		if (!waiting.signal.aborted) throw error;
		console.error(`GET ${path.split('?')[0]} sent nothing for ${FILE_START_TIMEOUT_MS / 1000}s`);
		return new Response(null, { status: 504 });
	} finally {
		clearTimeout(timer);
	}
}

export async function apiFetch(event: ApiEvent, path: string, init?: RequestInit, options: FetchOptions = {}): Promise<Response> {
	if (options.file) return fetchFile(event, path, init, options);
	const isGet = !init?.method || init.method.toUpperCase() === 'GET';
	if (isGet && path === '/api/sessions' && !init?.headers && !init?.signal && event.locals) {
		let pending = sessionsInRequest.get(event.locals);
		if (!pending) {
			pending = fetchWithAuthRetry(event, path, init, options).then((res) => {
				if (!res.ok) sessionsInRequest.delete(event.locals);
				return res;
			});
			sessionsInRequest.set(event.locals, pending);
		}
		const resolved = await pending;
		return resolved.clone();
	}
	return fetchWithAuthRetry(event, path, init, options);
}
