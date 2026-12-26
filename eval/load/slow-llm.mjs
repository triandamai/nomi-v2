import http from 'node:http';

const PAGES = [
	{ path: 'index.html', name: 'Kasir' },
	{ path: 'laporan.html', name: 'Laporan harian' },
	{ path: 'menu.html', name: 'Menu' },
];

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const todos = (status) => PAGES.map((page, index) => ({ id: `t${index + 1}`, text: page.name, status, path: `/${page.path}` }));

function pageText(name, words) {
	const filler = Array.from({ length: words }, (_, index) => `<p>Pesanan ${index + 1}</p>`).join('\n');
	return `<!doctype html>\n<html lang="id">\n<head><meta charset="utf-8"><title>${name}</title></head>\n<body><h1>${name}</h1>\n${filler}\n</body>\n</html>`;
}

function stepAfter(done, wordsPerPage) {
	const steps = [
		{ call: ['update_todos', { items: todos('in_progress') }] },
		...PAGES.map(({ path, name }) => ({ words: wordsPerPage, call: ['write_file', { path, content: pageText(name, wordsPerPage) }] })),
		{ call: ['update_todos', { items: todos('done') }] },
		{ call: ['build_ready', { pages: PAGES.map(({ path, name }) => ({ name, path: `/${path}` })), left_out: [], problems: [] }] },
		{ text: 'Versi pertama sudah jadi. Coba buka halaman kasirnya dulu.' },
	];
	return steps[Math.min(done, steps.length - 1)];
}

function doneSoFar(messages) {
	const asked = messages.map(({ role }) => role).lastIndexOf('user');
	return messages.slice(asked + 1).filter(({ role }) => role === 'tool').length;
}

const inPieces = (text, pieces) => {
	const size = Math.ceil(text.length / Math.max(1, pieces));
	return Array.from({ length: Math.ceil(text.length / size) }, (_, index) => text.slice(index * size, (index + 1) * size));
};

export async function startSlowModel({ port = 0, firstWordMs = 1500, wordsPerSecond = 60, wordsPerPage = 700 } = {}) {
	let blockedUntil = 0;
	let calls = 0;
	let refused = 0;
	let running = 0;
	let most = 0;

	async function answer(req, res) {
		let body = '';
		for await (const chunk of req) body += chunk;
		if (req.method === 'GET') return void res.end(JSON.stringify({ object: 'list', data: [{ id: 'mock' }] }));
		if (Date.now() < blockedUntil) {
			refused += 1;
			res.writeHead(429, { 'content-type': 'application/json' });
			return void res.end(JSON.stringify({ error: { message: 'Rate limit reached, try again later', type: 'rate_limit_error' } }));
		}
		const { stream, tools = [], messages } = JSON.parse(body);
		const builds = tools.some((tool) => tool.function?.name === 'build_ready');
		const step = builds ? stepAfter(doneSoFar(messages), wordsPerPage) : { text: 'Kasir Kopi Teduh' };
		const words = step.words ?? 20;
		const usage = { prompt_tokens: 900, completion_tokens: words, total_tokens: 900 + words };
		const base = { id: `c${++calls}`, model: 'mock' };
		if (!stream) {
			res.setHeader('content-type', 'application/json');
			return void res.end(JSON.stringify({ ...base, object: 'chat.completion', choices: [{ index: 0, message: { role: 'assistant', content: step.text }, finish_reason: 'stop' }], usage }));
		}
		const send = (choices, extra = {}) => res.write(`data: ${JSON.stringify({ ...base, object: 'chat.completion.chunk', choices, ...extra })}\n\n`);
		const say = (delta, finish_reason = null) => send([{ index: 0, delta, finish_reason }]);
		await sleep(firstWordMs);
		res.setHeader('content-type', 'text/event-stream');
		if (step.call) say({ tool_calls: [{ index: 0, id: `t${calls}`, type: 'function', function: { name: step.call[0], arguments: '' } }] });
		const text = step.call ? JSON.stringify(step.call[1]) : step.text;
		const beats = Math.max(1, Math.round((words / wordsPerSecond) * 10));
		for (const piece of inPieces(text, beats)) {
			if (res.destroyed) return;
			say(step.call ? { tool_calls: [{ index: 0, function: { arguments: piece } }] } : { content: piece });
			await sleep(100);
		}
		say({}, step.call ? 'tool_calls' : 'stop');
		send([], { usage });
		res.end('data: [DONE]\n\n');
	}

	const server = http.createServer(async (req, res) => {
		running += 1;
		most = Math.max(most, running);
		try {
			await answer(req, res);
		} catch {
			res.destroy();
		} finally {
			running -= 1;
		}
	});
	await new Promise((ready) => server.listen(port, '127.0.0.1', ready));
	return {
		url: `http://127.0.0.1:${server.address().port}`,
		block: (ms) => (blockedUntil = Date.now() + ms),
		stats: () => ({ calls, refused, running, most }),
		close: () => {
			server.closeAllConnections();
			return new Promise((closed) => server.close(closed));
		},
	};
}
