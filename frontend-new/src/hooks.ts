import type { Reroute } from '@sveltejs/kit';
import { building } from '$app/environment';
import { env } from '$env/dynamic/public';
import { routeOf } from '$lib/docs/static-path';
import { domainsFrom, landingRoute, onLanding } from '$lib/domains';

export const reroute: Reroute = async ({ url, fetch }) => {
	if (__DS_STATIC__) return routeOf(url.pathname);
	if (building) return undefined;
	const domains = domainsFrom(env);
	if (!onLanding(url.hostname, domains) || url.pathname !== '/') return undefined;
	let beta: 'open' | 'closed' = 'open';
	try {
		const response = await fetch('/waitlist/status', { cache: 'no-store' });
		if (response.ok) {
			const body = (await response.json()) as { beta?: 'open' | 'closed' };
			if (body.beta === 'closed') beta = 'closed';
		}
	} catch {
		beta = 'open';
	}
	return landingRoute(url, domains, beta);
};
