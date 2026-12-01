import { request as httpRequest } from 'node:http';
import { request as httpsRequest } from 'node:https';

// News and offers emails carry `List-Unsubscribe: <APP_URL/unsubscribe/:token/one-click>` with
// `List-Unsubscribe-Post: List-Unsubscribe=One-Click` (RFC 8058): a mail app's own Unsubscribe
// button posts that form from its servers, with no Origin. SvelteKit's CSRF check refuses a form
// from another origin, so it's answered here, before SvelteKit: the token goes on to the backend
// as JSON, with none of the caller's headers. The page at /unsubscribe/:token is SvelteKit's.

const ONE_CLICK_PATH = /^\/unsubscribe\/([0-9a-f]{64})\/one-click$/;
const MAX_BODY_BYTES = 1024;

/**
 * Handles `POST /unsubscribe/:token/one-click`; returns false for every other request.
 * @param {import('node:http').IncomingMessage} req
 * @param {import('node:http').ServerResponse} res
 * @param {{ apiUrl?: string }} [options]
 */
export function handleOneClickUnsubscribe(req, res, options = {}) {
	const match = (req.url ?? '').split('?')[0].match(ONE_CLICK_PATH);
	if (req.method !== 'POST' || !match) return false;

	const answer = (/** @type {number} */ status) => {
		if (!res.headersSent) res.writeHead(status, { 'content-type': 'text/plain; charset=utf-8' }).end(status === 200 ? 'Unsubscribed' : '');
	};
	let size = 0;
	req.on('data', (/** @type {Buffer} */ chunk) => {
		size += chunk.length;
		if (size > MAX_BODY_BYTES) req.destroy();
	});
	req.on('error', () => answer(400));
	req.on('end', () => {
		const body = JSON.stringify({ token: match[1] });
		const target = new URL('/api/email/unsubscribe', options.apiUrl ?? process.env.API_URL ?? 'http://localhost:8080');
		const send = target.protocol === 'https:' ? httpsRequest : httpRequest;
		const upstream = send(target, { method: 'POST', headers: { 'content-type': 'application/json', 'content-length': String(Buffer.byteLength(body)) } }, (response) => {
			response.resume();
			const status = response.statusCode ?? 502;
			answer(status < 300 ? 200 : status === 404 ? 404 : 502);
		});
		upstream.on('error', () => answer(502));
		upstream.end(body);
	});
	return true;
}
