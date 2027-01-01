import { error, redirect, type Handle, type HandleServerError } from '@sveltejs/kit';
import { personForSession } from '$server/accounts';
import { ensureReady, runWithOwnDb } from '$server/db';
import { SESSION_COOKIE } from '$server/session-cookie';

const OPEN_PATHS = [/^\/login\/?$/, /^\/setup\/?$/, /^\/invite\/[^/]+\/?$/, /^\/health\/?$/, /^\/api\/mcp\/?$/, /^\/api\/notes\/?$/, /^\/api\/library\/[^/]+\/?$/, /^\/api\/pictures\/[^/]+\/?$/, /^\/api\/uploads\/[^/]+\/?$/];

const NEVER_REDIRECTED = [/^\/picture\//, /^\/removed\/./, /^\/counts\/?$/, /^\/boards\/choose\/?$/, /^\/boards\/[^/]+\/save\/?$/];

const LARGEST_FORM = 512 * 1024;

function isTooLarge({ headers }: Request): boolean {
	const length = headers.get('content-length');
	return length === null ? headers.has('transfer-encoding') : Number(length) > LARGEST_FORM;
}

const PRIVATE_HEADERS = {
	'X-Frame-Options': 'DENY',
	'X-Content-Type-Options': 'nosniff',
	'Referrer-Policy': 'same-origin',
	'X-Robots-Tag': 'noindex, nofollow',
};

const answer: Handle = async ({ event, resolve }) => {
	const { pathname, search } = event.url;
	if (!pathname.startsWith('/api/') && isTooLarge(event.request)) error(413, 'That is too large.');
	await ensureReady();
	const token = event.cookies.get(SESSION_COOKIE);
	event.locals.person = token ? await personForSession(token) : null;

	if (!event.locals.person && !OPEN_PATHS.some((path) => path.test(pathname))) {
		if (NEVER_REDIRECTED.some((path) => path.test(pathname))) error(401, 'Sign in to see this.');
		const next = `${pathname}${search}`;
		redirect(303, next === '/' ? '/login' : `/login?next=${encodeURIComponent(next)}`);
	}

	const response = await resolve(event);
	for (const [name, value] of Object.entries(PRIVATE_HEADERS)) response.headers.set(name, value);
	return response;
};

export const handle: Handle = (request) => {
	const { env, ctx } = request.event.platform ?? {};
	const url = env?.HYPERDRIVE?.connectionString ?? env?.DATABASE_URL;
	if (!url || !ctx) return answer(request);
	return runWithOwnDb(url, async () => answer(request), (closing) => ctx.waitUntil(closing));
};

export const handleError: HandleServerError = ({ error: problem, status, message }) => {
	if (status >= 500) console.error(problem);
	return { message: status >= 500 ? 'Something went wrong on our side.' : message };
};
