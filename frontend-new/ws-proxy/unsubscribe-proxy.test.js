import { describe, it, expect, afterEach } from 'vitest';
import { createServer } from 'node:http';
import { handleOneClickUnsubscribe } from './unsubscribe-proxy.js';

const TOKEN = 'a'.repeat(64);

/** A fake backend that answers `status` and records what reaches it. */
async function startFakeBackend(status = 204) {
	const received = [];
	const server = createServer((req, res) => {
		const chunks = [];
		req.on('data', (chunk) => chunks.push(chunk));
		req.on('end', () => {
			received.push({ url: req.url, method: req.method, headers: req.headers, body: Buffer.concat(chunks).toString() });
			res.writeHead(status).end();
		});
	});
	await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
	return { server, received, url: `http://127.0.0.1:${server.address().port}` };
}

async function startProxy(apiUrl) {
	const server = createServer((req, res) => {
		if (!handleOneClickUnsubscribe(req, res, { apiUrl })) res.writeHead(404).end('sveltekit');
	});
	await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
	return { server, url: `http://127.0.0.1:${server.address().port}` };
}

const servers = [];
afterEach(() => {
	for (const server of servers.splice(0)) server.close();
});

describe('a mail app’s one-click unsubscribe (RFC 8058)', () => {
	it('posts the token to the backend as JSON, though it came as a form from no origin at all', async () => {
		const backend = await startFakeBackend();
		const proxy = await startProxy(backend.url);
		servers.push(backend.server, proxy.server);
		const response = await fetch(`${proxy.url}/unsubscribe/${TOKEN}/one-click`, { method: 'POST', body: 'List-Unsubscribe=One-Click', headers: { 'content-type': 'application/x-www-form-urlencoded', cookie: 'access_token=secret' } });
		expect(response.status).toBe(200);
		expect(backend.received).toHaveLength(1);
		expect(backend.received[0]).toMatchObject({ url: '/api/email/unsubscribe', method: 'POST', body: JSON.stringify({ token: TOKEN }) });
		expect(backend.received[0].headers['content-type']).toBe('application/json');
		expect(backend.received[0].headers.cookie).toBeUndefined();
	});

	it('says a token that belongs to no one isn’t found, and a backend that fails, that it failed', async () => {
		for (const [status, expected] of [[404, 404], [500, 502]]) {
			const backend = await startFakeBackend(status);
			const proxy = await startProxy(backend.url);
			servers.push(backend.server, proxy.server);
			expect((await fetch(`${proxy.url}/unsubscribe/${TOKEN}/one-click`, { method: 'POST', body: 'List-Unsubscribe=One-Click' })).status).toBe(expected);
		}
	});

	it('answers 502 when the backend can’t be reached', async () => {
		const proxy = await startProxy('http://127.0.0.1:9');
		servers.push(proxy.server);
		expect((await fetch(`${proxy.url}/unsubscribe/${TOKEN}/one-click`, { method: 'POST', body: 'List-Unsubscribe=One-Click' })).status).toBe(502);
	});

	it('leaves every other request to the app', async () => {
		const backend = await startFakeBackend();
		const proxy = await startProxy(backend.url);
		servers.push(backend.server, proxy.server);
		for (const [method, path] of [['GET', `/unsubscribe/${TOKEN}/one-click`], ['POST', `/unsubscribe/${TOKEN}`], ['POST', '/unsubscribe/not-a-token/one-click'], ['POST', `/unsubscribe/${TOKEN.toUpperCase()}/one-click`]]) {
			const other = await fetch(`${proxy.url}${path}`, { method, ...(method === 'POST' && { body: 'x' }) });
			expect(await other.text()).toBe('sveltekit');
		}
		expect(backend.received).toEqual([]);
	});
});
