const SLUG_RE = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/;

const SHARE_RE = /^dev-[0-9a-f]{32}(-staging)?$/;
const ROUTER_HEADER = 'x-nomi-router';
// x-forwarded-host may be rewritten by a proxy in front of Nomi's API; this one isn't.
const OPENED_HEADER = 'x-nomi-opened';

export function normalizeHost(rawHost) {
	const withoutPort = String(rawHost ?? '')
		.trim()
		.split(':')[0]
		.trim();
	return withoutPort.replace(/\.+$/, '').toLowerCase();
}

export function extractSubdomainSlug(hostname, baseDomain) {
	const host = normalizeHost(hostname);
	const base = normalizeHost(baseDomain);
	if (!host || !base || host === base) return null;
	const suffix = `.${base}`;
	if (!host.endsWith(suffix)) return null;
	const label = host.slice(0, -suffix.length);
	if (!SLUG_RE.test(label)) return null;
	return label;
}

function statusPage(status, title, detail, extraHeaders = {}) {
	const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>${title}</title>
<style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0b0c0e;color:#eef0f4;font:15px/1.5 system-ui,-apple-system,sans-serif}
main{max-width:420px;padding:32px;text-align:center}
h1{margin:0 0 8px;font-size:20px;font-weight:600}
p{margin:0;color:#9aa1ad}
</style>
</head>
<body><main><h1>${title}</h1><p>${detail}</p></main></body>
</html>`;
	return new Response(html, {
		status,
		headers: {
			'content-type': 'text/html; charset=utf-8',
			'cache-control': 'no-store',
			...extraHeaders,
		},
	});
}

function isMissingWorkerError(err) {
	const msg = String(err?.message ?? err ?? '').toLowerCase();
	return (
		msg.includes('does not exist') ||
		msg.includes('worker not found') ||
		msg.includes('script not found') ||
		msg.includes('could not find script')
	);
}

function originUrl(origin, requested) {
	try {
		const base = new URL(origin);
		if (base.protocol !== 'https:') return null;
		const target = new URL(requested);
		target.protocol = 'https:';
		target.host = base.host;
		target.port = base.port;
		return target.href;
	} catch {
		return null;
	}
}

const KV_READ_OPTIONS = { type: 'json', cacheTtl: 60 };

async function resolveRoute(hostname, baseDomain, kv) {
	const subdomainSlug = extractSubdomainSlug(hostname, baseDomain);
	if (subdomainSlug) {
		return { slug: subdomainSlug, domainOffline: false };
	}
	if (hostname === baseDomain || !kv) {
		return null;
	}
	const record = await kv.get(`domain:${hostname}`, KV_READ_OPTIONS).catch(() => null);
	if (!record) return null;
	if (typeof record === 'string') {
		return SLUG_RE.test(record) ? { slug: record, domainOffline: false } : null;
	}
	if (typeof record === 'object' && typeof record.slug === 'string' && SLUG_RE.test(record.slug)) {
		return { slug: record.slug, domainOffline: Boolean(record.offline) };
	}
	return null;
}

async function openSharedLink(request, env, { hostname, staging, url }) {
	const api = staging ? env.NOMI_STAGING_API_ORIGIN : env.NOMI_API_ORIGIN;
	const known = env.APP_ROUTES
		? await env.APP_ROUTES.get(staging ? 'previews-staging' : 'previews', KV_READ_OPTIONS).catch(() => null)
		: null;
	const target = api && originUrl(api, url);
	if (!target || !known?.key) {
		return statusPage(404, 'Preview not found', 'Ask the person who sent this link for a new one.');
	}
	const headers = new Headers(request.headers);
	headers.set('x-forwarded-host', hostname);
	headers.set('x-forwarded-proto', 'https');
	headers.set('x-forwarded-for', request.headers.get('cf-connecting-ip') ?? '');
	headers.set(ROUTER_HEADER, known.key);
	headers.set(OPENED_HEADER, hostname);
	try {
		return await fetch(new Request(target, new Request(request, { headers, redirect: 'manual' })));
	} catch {
		return statusPage(502, 'Preview unavailable', 'It could not be reached right now. Try again in a moment.');
	}
}

export default {
	async fetch(request, env) {
		const url = new URL(request.url);
		const baseDomain = normalizeHost(env.APPS_BASE_DOMAIN || 'nomiapp.wb.id');
		if (url.pathname === '/__nomi_router_health') {
			return Response.json(
				{ status: 'ok', base_domain: baseDomain },
				{ headers: { 'cache-control': 'no-store', 'x-nomi-router-previews': '1' } }
			);
		}

		const hostname = normalizeHost(request.headers.get('host') || url.hostname);
		const resolved = await resolveRoute(hostname, baseDomain, env.APP_ROUTES);
		if (!resolved) {
			return statusPage(404, 'App not found', 'Nothing is published at this address yet.');
		}

		const shared = hostname.endsWith(`.${baseDomain}`) ? SHARE_RE.exec(resolved.slug) : null;
		if (shared) {
			return openSharedLink(request, env, { hostname, staging: Boolean(shared[1]), url });
		}

		if (resolved.domainOffline) {
			return statusPage(503, 'App is offline', 'The owner has taken this app offline.', {
				'retry-after': '60',
			});
		}

		let origin = null;
		if (env.APP_ROUTES) {
			const appState = await env.APP_ROUTES.get(`app:${resolved.slug}`, KV_READ_OPTIONS).catch(() => null);
			if (appState && typeof appState === 'object' && appState.offline) {
				return statusPage(503, 'App is offline', 'The owner has taken this app offline.', {
					'retry-after': '60',
				});
			}
			origin = appState?.origin ?? null;
		}

		const headers = new Headers(request.headers);
		headers.delete(ROUTER_HEADER);
		headers.delete(OPENED_HEADER);
		headers.set('x-forwarded-host', hostname);
		headers.set('x-forwarded-proto', url.protocol.replace(':', '') || 'https');

		if (origin) {
			const target = originUrl(origin, url);
			if (!target) {
				return statusPage(502, 'App unavailable', 'The app could not be reached right now.');
			}
			try {
				return await fetch(new Request(target, new Request(request, { headers, redirect: 'manual' })));
			} catch {
				return statusPage(502, 'App failed to respond', 'The app could not be reached right now.');
			}
		}

		if (!env.DISPATCHER) {
			return fetch(new Request(request, { headers, redirect: 'manual' }));
		}

		let worker;
		try {
			worker = env.DISPATCHER.get(resolved.slug);
		} catch (err) {
			if (isMissingWorkerError(err)) {
				return statusPage(404, 'App not found', 'Nothing is published at this address yet.');
			}
			return statusPage(502, 'App unavailable', 'The app could not be reached right now.');
		}

		const forwardedRequest = new Request(request, { headers });

		try {
			return await worker.fetch(forwardedRequest);
		} catch (err) {
			if (isMissingWorkerError(err)) {
				return statusPage(404, 'App not found', 'Nothing is published at this address yet.');
			}
			return statusPage(502, 'App failed to respond', 'The app encountered an unexpected error.');
		}
	},
};
