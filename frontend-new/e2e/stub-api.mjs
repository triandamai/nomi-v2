// A stand-in for the backend API, for the e2e smoke tests: it accepts the access token
// `e2e-token`, renews `e2e-refresh` into it, and serves the person's activity feed.
import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';

const port = Number(process.env.STUB_API_PORT ?? 4180);
/** The device id that sees Nomi down for maintenance (smoke.e2e.ts). */
const MAINTENANCE_DEVICE = '00000000-0000-4000-8000-00000000d0e5';
const BETA_CLOSED_DEVICE = '00000000-0000-4000-8000-0000000be7a0';

const LEGAL = {
	privasi: {
		slug: 'privasi',
		titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' },
		summaries: { id: 'Data pribadi apa yang diproses Nomi.', en: 'What personal data Nomi processes.' },
		body: { id: '## Ringkasan\n\nKami memproses data yang Anda berikan. Lihat [Syarat dan Ketentuan](/legal/ketentuan).\n\n## 1. Siapa kami\n\nPT Gak Kemahalan Gak Kemurahan.', en: '## Summary\n\nWe process the data you give us. See the [Terms](/legal/ketentuan).\n\n## 1. Who we are\n\nPT Gak Kemahalan Gak Kemurahan.' },
	},
	ketentuan: {
		slug: 'ketentuan',
		titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' },
		summaries: { id: 'Aturan memakai Nomi.', en: 'The rules for using Nomi.' },
		body: { id: '## 1. Akun\n\nSatu akun per orang.', en: '## 1. Accounts\n\nOne account per person.' },
	},
};

const server = createServer((req, res) => {
	if (req.method === 'POST' && req.url === '/api/auth/refresh') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { refresh_token } = JSON.parse(body || '{}');
			if (refresh_token !== 'e2e-refresh') return res.writeHead(401).end();
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ access_token: 'e2e-token' }));
		});
		return;
	}
	if (req.url === '/health') return res.writeHead(200).end('ok');
	// Down for maintenance, but only for the browser whose device id says so (the frontend sends
	// X-Device-Id on every call), so the other tests run as usual.
	if (req.url === '/api/maintenance') {
		const down = req.headers['x-device-id'] === MAINTENANCE_DEVICE;
		const state = down ? { enabled: true, message: 'Moving to a bigger database.', until: '2026-11-10T14:00:00Z' } : { enabled: false, message: null, until: null };
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(state));
	}
	if (req.url === '/api/waitlist/status') {
		const beta = req.headers['x-device-id'] === BETA_CLOSED_DEVICE ? 'closed' : 'open';
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ open: true, closed_message: '', launch_date: '2027-02-07', beta }));
	}
	if (req.method === 'POST' && (req.url === '/api/waitlist' || req.url === '/api/waitlist/events')) {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { email = '' } = JSON.parse(body || '{}');
			if (req.url === '/api/waitlist/events') return res.writeHead(204).end();
			if (email.endsWith('@mailinator.com')) return res.writeHead(400, { 'content-type': 'application/json' }).end(JSON.stringify({ error: 'disposable_email' }));
			res.writeHead(202).end();
		});
		return;
	}
	// The published legal documents (the backend's /api/legal/documents, edited in Admin): two of them.
	const legal = /^\/api\/legal\/documents(?:\/([a-z0-9-]+)(?:\/versions\/([^/?]+))?)?(?:\?|$)/.exec(req.url ?? '');
	if (legal) {
		const [, slug, version] = legal;
		const lang = new URL(req.url ?? '', 'http://stub').searchParams.get('lang') === 'en' ? 'en' : 'id';
		const json = (body) => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(body));
		if (!slug) return json(Object.values(LEGAL).map((doc) => ({ slug: doc.slug, version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: doc.titles, summaries: doc.summaries })));
		const doc = LEGAL[slug];
		if (!doc || (version && version !== '1.0')) return res.writeHead(404).end();
		return json({
			slug,
			lang,
			version: '1.0',
			title: doc.titles[lang],
			summary: doc.summaries[lang],
			body_md: doc.body[lang],
			effective_at: '2027-01-01T00:00:00Z',
			published_at: '2026-12-15T00:00:00Z',
			history: [{ version: '1.0', effective_at: '2027-01-01T00:00:00Z', published_at: '2026-12-15T00:00:00Z', material: true }],
		});
	}
	res.writeHead(404).end();
});

const wss = new WebSocketServer({ noServer: true });
server.on('upgrade', (request, socket, head) => {
	if (request.url !== '/api/me/activity/ws' || request.headers.authorization !== 'Bearer e2e-token') {
		socket.end('HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n');
		return;
	}
	wss.handleUpgrade(request, socket, head, (ws) => ws.send(JSON.stringify({ kind: 'Hello' })));
});

server.listen(port, '127.0.0.1', () => console.log(`stub API on http://127.0.0.1:${port}`));
