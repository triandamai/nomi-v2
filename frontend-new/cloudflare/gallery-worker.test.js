import { describe, expect, it, vi } from 'vitest';
import { createGalleryHandler, pickNewestStagingBranch } from './gallery-worker.js';

describe('Cloudflare gallery worker API for Nomi Flows', () => {
	const env = {
		FLOWS_ENV: 'staging',
		GITHUB_REPO: 'triandamai/nomi-v2',
		GITHUB_TOKEN: 'ghp_server_test',
		PUBLIC_APP_ORIGIN: 'https://app-staging.nomi.build',
		PUBLIC_LANDING_ORIGIN: 'https://staging.nomi.build',
		ASSETS: { fetch: vi.fn(async () => new Response('static-ok', { status: 200 })) },
	};

	it('picks the highest semver staging branch', () => {
		expect(pickNewestStagingBranch(['main', 'staging/0.1.40', 'staging/0.1.43', 'staging/0.1.42'])).toBe('staging/0.1.43');
		expect(pickNewestStagingBranch(['main', 'feat/x'])).toBe('main');
	});

	it('redirects root / to /flows and returns config', async () => {
		const handler = createGalleryHandler();
		const redir = await handler.fetch(new Request('https://flows.nomi.test/'), env);
		expect(redir.status).toBe(302);
		expect(redir.headers.get('location')).toBe('https://flows.nomi.test/flows');

		const cfgRes = await handler.fetch(new Request('https://flows.nomi.test/api/flows/config'), env);
		expect(cfgRes.status).toBe(200);
		const cfg = await cfgRes.json();
		expect(cfg.env).toBe('staging');
		expect(cfg.appOrigin).toBe('https://app-staging.nomi.build');
		expect(cfg.canWrite).toBe(true);
		expect(cfg.serverGitHubConfigured).toBe(true);
	});

	it('blocks cross-origin and unauthenticated saves, and rejects unsafe filenames', async () => {
		const handler = createGalleryHandler();
		const cross = await handler.fetch(
			new Request('https://flows.nomi.test/api/flows/save', {
				method: 'POST',
				headers: { origin: 'https://evil.test' },
			}),
			env,
		);
		expect(cross.status).toBe(403);

		const noAuth = await handler.fetch(
			new Request('https://flows.nomi.test/api/flows/save', { method: 'POST', body: '{}' }),
			{ ...env, GITHUB_TOKEN: '' },
		);
		expect(noAuth.status).toBe(401);

		const badFile = await handler.fetch(
			new Request('https://flows.nomi.test/api/flows/save', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ file: '../secrets.flow.json', json: '{"version":1,"frames":[]}' }),
			}),
			env,
		);
		expect(badFile.status).toBe(400);
	});

	it('commits a .flow.json update to a new branch and opens a PR targeting newest staging', async () => {
		const calls = [];
		const fetcher = vi.fn(async (input, init) => {
			const url = String(input);
			const method = init?.method || 'GET';
			calls.push({ method, url });
			if (url.endsWith('/branches?per_page=100')) {
				return new Response(JSON.stringify([{ name: 'main' }, { name: 'staging/0.1.43' }]), { status: 200 });
			}
			if (url.includes('/git/ref/heads/staging%2F0.1.43')) {
				return new Response(JSON.stringify({ object: { sha: 'abc1234' } }), { status: 200 });
			}
			if (url.endsWith('/git/refs') && method === 'POST') {
				return new Response(JSON.stringify({ ref: 'refs/heads/flows/auth-02' }), { status: 201 });
			}
			if (url.includes('/contents/docs/ux/flows/AUTH-02-register-and-verify.flow.json') && method === 'GET') {
				return new Response(JSON.stringify({ sha: 'oldsha', content: btoa('{"version":1,"frames":[]}') }), { status: 200 });
			}
			if (url.includes('/contents/docs/ux/flows/AUTH-02-register-and-verify.flow.json') && method === 'PUT') {
				return new Response(JSON.stringify({ commit: { html_url: 'https://github.com/triandamai/nomi-v2/commit/111' } }), { status: 200 });
			}
			if (url.includes('/contents/docs/ux/flows/AUTH-02-register-and-verify.md') && method === 'GET') {
				return new Response(JSON.stringify({ sha: 'mdsha', content: btoa('- **Flow:** `docs/ux/flows/AUTH-02-register-and-verify.flow.json`\n') }), { status: 200 });
			}
			if (url.endsWith('/pulls') && method === 'POST') {
				return new Response(JSON.stringify({ number: 560, html_url: 'https://github.com/triandamai/nomi-v2/pull/560' }), { status: 201 });
			}
			return new Response('{}', { status: 404 });
		});

		const handler = createGalleryHandler({ fetcher });
		const res = await handler.fetch(
			new Request('https://flows.nomi.test/api/flows/save', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					file: 'AUTH-02-register-and-verify.flow.json',
					json: JSON.stringify({ version: 1, storyId: 'AUTH-02', route: '/(auth)/register', sections: [], frames: [{ id: 'f1' }], edges: [] }),
				}),
			}),
			env,
		);
		expect(res.status).toBe(200);
		const body = await res.json();
		expect(body.ok).toBe(true);
		expect(body.baseBranch).toBe('staging/0.1.43');
		expect(body.prNumber).toBe(560);
		expect(body.prUrl).toBe('https://github.com/triandamai/nomi-v2/pull/560');
		expect(calls.some((c) => c.method === 'PUT' && c.url.includes('AUTH-02-register-and-verify.flow.json'))).toBe(true);
	});

	it('fetches a live .flow.json file from a specific branch ref', async () => {
		const fetcher = vi.fn(async (input) => {
			expect(String(input)).toContain('AUTH-02-register-and-verify.flow.json?ref=staging%2F0.1.43');
			return new Response('{"version":1,"frames":[]}', { status: 200 });
		});
		const handler = createGalleryHandler({ fetcher });
		const res = await handler.fetch(
			new Request('https://flows.nomi.test/api/flows/doc?file=AUTH-02-register-and-verify.flow.json&ref=staging/0.1.43'),
			env,
		);
		expect(res.status).toBe(200);
		const body = await res.json();
		expect(body.ok).toBe(true);
		expect(body.ref).toBe('staging/0.1.43');
	});

	it('falls back gracefully with HTTP 200 when GitHub commits API is rate-limited or unavailable', async () => {
		const fetcher = vi.fn(async (input) => {
			const url = String(input);
			if (url.endsWith('/branches?per_page=100')) {
				return new Response(JSON.stringify([{ name: 'staging/0.1.46' }]), { status: 200 });
			}
			return new Response(JSON.stringify({ message: 'API rate limit exceeded' }), { status: 403 });
		});
		const handler = createGalleryHandler({ fetcher });
		const res = await handler.fetch(new Request('https://flows.nomi.test/api/flows/deploys'), {
			...env,
			GITHUB_TOKEN: '',
		});
		expect(res.status).toBe(200);
		const body = await res.json();
		expect(body.ok).toBe(true);
		expect(body.baseBranch).toBe('staging/0.1.46');
		expect(body.deploys).toEqual([]);
		expect(body.fallback).toBe(true);
	});
});
