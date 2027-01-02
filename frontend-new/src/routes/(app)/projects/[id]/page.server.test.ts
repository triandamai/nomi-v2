import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

const env = vi.hoisted((): Record<string, string | undefined> => ({ API_URL: 'http://api.test' }));
vi.mock('$env/dynamic/private', () => ({ env }));

const { load, actions } = await import('./+page.server');
const deploy = await import('./deploy/+server');
const domainCheck = await import('./domain/check/+server');
const transferSearch = await import('./transfer/+server');
const summary = await import('./export/summary/+server');
const preview = await import('./preview/[...path]/+server');
const { sealPreview } = await import('$lib/server/previewGrant');
const app = await import('./app/+page.server');
const sandbox = await import('./sandbox/[action]/+server');
const presence = await import('./presence/+server');
const dump = await import('./database/dump/+server');
const rows = await import('./database/rows/+server');
const relay = await import('./database/relay/+server');
const autoconfig = await import('./database/autoconfig/+server');
const query = await import('./database/query/+server');
const queue = await import('./queue/+server');
const queueAsk = await import('./queue/[job]/+server');
const requests = await import('./requests/+server');
const bySession = await import('../session/[sessionId]/+page.server');

const at = (answer: Parameters<typeof fakeBackend>[0], params: Record<string, string>) => {
	const api = fakeBackend(answer);
	return { api, event: fakeEvent({ url: 'http://localhost/projects/p1', params, fetch: api.fetch, locals: { accessToken: 'token' } }) };
};

describe('a project’s workspace', () => {
	it('is not found when the project isn’t there', async () => {
		expect(await thrown(() => load(at(() => new Response('', { status: 404 }), { id: 'p1' }).event as never))).toMatchObject({ status: 404 });
	});

	it.each([
		[true, { role: null, businessType: 'retail', heardFrom: null }],
		[false, null],
	])('knows whether to ask who the person is, now that they have an app (%s)', async (asks, expected) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'static' });
			if (call.url.endsWith('/api/onboarding')) return json({ needed: false, step: 5, ask_later: asks, answers: { role: null, business_type: 'retail', heard_from: null } });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect(((await load(event as never)) as { askLater: unknown }).askLater).toEqual(expected);
	});

	it.each([
		['no sandbox for it', { runtime: 'browser', available: false }, 'sveltekit', '', false],
		['a sandbox', { runtime: 'sandbox', available: true }, 'sveltekit', '', false],
		['plain files', null, 'static', '', false],
		['a phone', null, 'sveltekit', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Mobile/15E148', false],
	])('never runs the app in the browser, isolated or not (%s)', async (_, sandbox, stack, agent, runs) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack });
			if (call.url.endsWith('/api/projects/p1/sandbox') && sandbox) return json({ ...sandbox, state: 'none', phase: 'idle', preview_url: null, error: null });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		if (agent) event.request.headers.set('user-agent', agent);
		expect((await load(event as never)) as object).toMatchObject({ deviceRun: runs });
		expect(Boolean(event.locals.isolated)).toBe(runs);
	});

	it('marks sandboxState as retry without booting the device runtime when SSR sandbox read returns 503', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', status: 'ready', version: 1 });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return new Response('', { status: 503 });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect((await load(event as never)) as object).toMatchObject({ sandbox: false, sandboxState: 'retry', deviceRun: false });
		expect(Boolean(event.locals.isolated)).toBe(false);
	});

	describe('a link that asks for this device', () => {
		const running = { runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: 'https://preview.test', error: null };
		const opened = (sandbox: object, over: object = {}) => {
			const { event } = at((call) => {
				if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', status: 'ready', version: 1 });
				if (call.url.endsWith('/api/projects/p1/sandbox')) return json(sandbox);
				if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
				return new Response('', { status: 404 });
			}, { id: 'p1' });
			return Object.assign(event, { url: new URL('http://localhost/projects/p1?run=device&open=menu') }, over);
		};

		it('opens the sandbox everyone shares while it runs', async () => {
			expect(await thrown(() => load(opened(running) as never))).toMatchObject({ status: 303, location: '/projects/p1?open=menu' });
		});

		it('opens the project the usual way while the sandbox is asleep, so opening it wakes the sandbox', async () => {
			expect(await load(opened({ ...running, state: 'stopped', phase: 'stopped', preview_url: null }) as never)).toMatchObject({ sandbox: true, deviceRun: false });
		});

		it('moves an open page over to the sandbox on its next read', async () => {
			expect(await load(opened(running, { isDataRequest: true }) as never)).toMatchObject({ sandbox: true, deviceRun: false });
		});
	});

	it.each([408, 429])('asks again instead of booting the device runtime when the sandbox read is put off (%i)', async (status) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', status: 'ready', version: 1 });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return new Response('', { status });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect((await load(event as never)) as object).toMatchObject({ sandboxState: 'retry', deviceRun: false });
	});

	it('marks sandboxState as cooling_down without booting the device runtime when sandbox is in cooldown', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', status: 'ready', version: 1 });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: false, unavailable_reason: 'cooling_down', state: 'error', phase: 'error', preview_url: null, error: 'provider failed' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect((await load(event as never)) as object).toMatchObject({ sandbox: false, sandboxState: 'cooling_down', sandboxError: 'provider failed', deviceRun: false });
		expect(Boolean(event.locals.isolated)).toBe(false);
	});

	it.each([
		['desktop', '', false],
		['phone', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Mobile/15E148', false],
	])('marks sandboxState as allowance_exceeded and never runs it in the browser instead (%s)', async (_, agent, runs) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', status: 'ready', version: 1 });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: false, unavailable_reason: 'allowance_exceeded', state: 'stopped', phase: 'stopped', preview_url: null, error: null });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		if (agent) event.request.headers.set('user-agent', agent);
		expect((await load(event as never)) as object).toMatchObject({ sandbox: false, sandboxState: 'allowance_exceeded', deviceRun: runs });
		expect(Boolean(event.locals.isolated)).toBe(runs);
	});

	it.each([
		[{ status: 'planning', version: 0 }, false],
		[{ status: 'building', version: 0 }, false],
		[{ status: 'building', version: 1 }, false],
		[{ status: 'ready', version: 0 }, false],
	])('opens a project without running it in the browser, built or not (%o)', async (made, runs) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [{ path: 'package.json' }], stack: 'sveltekit', ...made });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect((await load(event as never)) as object).toMatchObject({ deviceRun: runs });
		expect(Boolean(event.locals.isolated)).toBe(runs);
	});

	it('opens a presentation in Presentation Studio, with its chat and its newest deck', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Pitch deck', kind: 'presentation', session_id: 's1', files: [], stack: 'static' });
			if (call.url.endsWith('/api/sessions/s1/design')) return json({ previews: [{ version: 3, kind: 'deck', title: 'Pitch deck', preview_token: 'tk' }], approval: { version: 2 } });
			if (call.url.endsWith('/api/design/preview/tk/index.html')) return new Response('<div class="deck"><section class="slide"><h1>Warung</h1></section></div>');
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		const loaded = (await load(event as never)) as { kind?: string; title: string; studio: { deck: { version: number } | null; slides: unknown[]; approval: unknown } };
		expect(loaded.kind).toBe('presentation');
		expect(loaded.title).toBe('Pitch deck');
		expect(loaded.studio.deck?.version).toBe(3);
		expect(loaded.studio.slides).toEqual([{ title: 'Warung', notes: '' }]);
		expect(loaded.studio.approval).toEqual({ version: 2 });
	});

	it('opens a video in Video Maker Studio, with its chat, its newest video and its scenes', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Promo', kind: 'video', session_id: 's9', files: [], stack: 'static' });
			if (call.url.endsWith('/api/sessions/s9/design')) return json({ previews: [{ version: 1, kind: 'video', title: 'Promo', preview_token: 'v1' }, { version: 2, kind: 'video', title: 'Promo', preview_token: 'v2' }], approval: null });
			if (call.url.endsWith('/api/design/preview/v2/index.html')) return new Response('<div data-composition-id="main" data-duration="7"><div data-composition-id="intro" data-composition-src="compositions/intro.html" data-start="0" data-duration="3"></div></div>');
			if (call.url.includes('/api/sessions/s9/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		const loaded = (await load(event as never)) as { kind?: string; title: string; studio: { video: { version: number } | null; outline: { duration: number; scenes: { name: string }[] } | null } };
		expect(loaded.kind).toBe('video');
		expect(loaded.title).toBe('Promo');
		expect(loaded.studio.video?.version).toBe(2);
		expect(loaded.studio.outline?.duration).toBe(7000);
		expect(loaded.studio.outline?.scenes.map((scene) => scene.name)).toEqual(['Intro']);
	});

	it('opens a video Sora hasn’t saved yet in Video Maker Studio, waiting for it', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Promo', kind: 'video', session_id: 's9', files: [], stack: 'static' });
			if (call.url.endsWith('/api/sessions/s9/design')) return json({ previews: [], approval: null });
			if (call.url.includes('/api/sessions/s9/messages')) return json({ messages: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		const loaded = (await load(event as never)) as { kind?: string; studio: { video: unknown; outline: unknown } };
		expect([loaded.kind, loaded.studio.video, loaded.studio.outline]).toEqual(['video', null, null]);
	});

	it('serves the project’s files to a grant in the address, sandboxed, and nothing without one', async () => {
		const grant = sealPreview('p1', 'token-1');
		const { api, event } = at(() => new Response('<h1>Warung</h1>', { headers: { 'content-type': 'text/html' } }), { id: 'p1', path: `~${grant}/` });
		const response = await preview.GET({ ...event, locals: {} } as never);
		const html = await response.text();
		expect([response.status, response.headers.get('content-type')]).toEqual([200, 'text/html']);
		expect(html).toContain('<h1>Warung</h1>');
		expect(html).toContain('nomi:preview-state');
		expect(html).toContain('nomi:preview-sync');
		expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/projects/p1/preview', headers: { authorization: 'Bearer token-1' } });
		expect(response.headers.get('content-security-policy')).toBe('sandbox allow-scripts');
		expect(response.headers.get('x-content-type-options')).toBe('nosniff');
		expect(response.headers.get('referrer-policy')).toBe('no-referrer');
		const asset = at(() => new Response('body{}', { headers: { 'content-type': 'text/css' } }), { id: 'p1', path: `~${grant}/css/app.css` });
		const assetRes = await preview.GET(asset.event as never);
		expect(await assetRes.text()).toBe('body{}');
		expect(asset.api.calls[0].url).toBe('http://api.test/api/projects/p1/preview/css/app.css');
		for (const path of ['', 'index.html', `~${grant}`, `~${grant}/../../users`, `~${grant}/./a.css`, `~${sealPreview('p2', 'token-1')}/`, '~made-up/']) {
			const refused = at(() => new Response('<h1>Warung</h1>'), { id: 'p1', path });
			expect((await preview.GET(refused.event as never)).status, path).toBe(403);
			expect(refused.api.calls).toEqual([]);
		}
	});

	it('takes the backend’s links to the workspace', async () => {
		expect(await thrown(() => app.load({ params: { id: 'p1' } } as never))).toMatchObject({ status: 303, location: '/projects/p1' });
		expect(await thrown(() => bySession.load(at(() => json({ id: 'p1' }), { sessionId: 's1' }).event as never))).toMatchObject({ location: '/projects/p1' });
		expect(await thrown(() => bySession.load(at(() => new Response('', { status: 404 }), { sessionId: 's1' }).event as never))).toMatchObject({ location: '/chat/s1' });
	});

	it('rolls back', async () => {
		const back = at(() => json({}, 202), { id: 'p1' });
		const withForm = { ...back.event, request: new Request('http://localhost/projects/p1', { method: 'POST', body: new URLSearchParams({ publish: 'pub1' }) }) };
		expect(await actions.rollback(withForm as never)).toEqual({ rolledBack: 'pub1' });
		expect(back.api.calls[0].url).toBe('http://api.test/api/projects/p1/deploy/publishes/pub1/rollback');
	});

	it('gives the deploy overview to look at again', async () => {
		const response = await deploy.GET(at(() => json({ available: false, publishes: [] }), { id: 'p1' }).event as never);
		expect(await response.json()).toEqual({ available: false, publishes: [] });
	});

	it('changes the address, and passes on why not with free names', async () => {
		const form = (body: Record<string, string>, answer: Parameters<typeof fakeBackend>[0]) => {
			const { api, event } = at(answer, { id: 'p1' });
			return { api, event: { ...event, request: new Request('http://localhost/projects/p1', { method: 'POST', body: new URLSearchParams(body) }) } };
		};
		const done = form({ name: ' Kopi ' }, () => json({ url: 'https://kopi.trian.space' }));
		expect(await actions.domain(done.event as never)).toEqual({ url: 'https://kopi.trian.space' });
		expect(done.api.calls[0].body).toEqual({ subdomain: 'kopi' });
		expect(await actions.domain(form({ name: 'kopi' }, () => json({ available: false, message: 'taken', suggestions: ['kopi-1'] }, 409)).event as never)).toMatchObject({ status: 409, data: { message: 'taken', suggestions: ['kopi-1'] } });
		expect(await actions.domain(form({ name: '' }, () => json({})).event as never)).toMatchObject({ status: 400 });
	});

	it('checks a name for the field', async () => {
		const { api, event } = at(() => json({ available: true }), { id: 'p1' });
		const response = await domainCheck.GET({ ...event, url: new URL('http://localhost/projects/p1/domain/check?name=kopi') } as never);
		expect(await response.json()).toEqual({ available: true });
		expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/domain/check?subdomain=kopi');
	});

	const posted = (body: Record<string, string>, answer: Parameters<typeof fakeBackend>[0]) => {
		const { api, event } = at(answer, { id: 'p1' });
		return { api, event: { ...event, request: new Request('http://localhost/projects/p1', { method: 'POST', body: new URLSearchParams(body) }) } };
	};

	it('transfers to a workspace, then leaves for Projects', async () => {
		const done = posted({ to: 'w2', name: 'warung' }, () => new Response(null, { status: 204 }));
		expect(await thrown(() => actions.transfer(done.event as never))).toMatchObject({ status: 303, location: '/projects?moved=warung' });
		expect(done.api.calls[0].body).toEqual({ target_org_id: 'w2', confirm_name: 'warung' });
		expect(await actions.transfer(posted({ name: 'warung' }, () => new Response(null, { status: 204 })).event as never)).toMatchObject({ status: 400 });
	});

	it('takes the app down', async () => {
		const down = posted({}, () => new Response(null, { status: 204 }));
		expect(await actions.takedown(down.event as never)).toEqual({ takenDown: true });
		expect(down.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/projects/p1/deploy/environments/production' });
	});

	it('deletes only once the project’s name is typed', async () => {
		const project = (call: { method: string; url: string }) =>
			call.method === 'DELETE' ? new Response(null, { status: 204 }) : call.url.endsWith('/api/projects') ? json({ org_id: 'w', projects: [] }) : json({ id: 'p1', name: 'warung', session_id: 's1' });
		expect(await actions.delete(posted({ name: 'warun' }, project).event as never)).toMatchObject({ status: 400, data: { field: 'name' } });
		const gone = posted({ name: 'warung' }, project);
		expect(await thrown(() => actions.delete(gone.event as never))).toMatchObject({ status: 303, location: '/projects?deleted=warung' });
		expect(gone.api.calls.at(-1)).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/projects/p1' });
	});

	it('finds workspaces to move to', async () => {
		const { api, event } = at(() => json([{ id: 'w2', name: 'Kopi Kita' }]), { id: 'p1' });
		const response = await transferSearch.GET({ ...event, url: new URL('http://localhost/projects/p1/transfer?q=kopi') } as never);
		expect(await response.json()).toEqual([{ id: 'w2', name: 'Kopi Kita' }]);
		expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/transfer/orgs?q=kopi');
	});

	it('invites, changes roles, removes and limits access, refusing what’s malformed', async () => {
		const ok = () => new Response(null, { status: 204 });
		const invited = posted({ email: ' Sari@Kopi.id ', role: 'view' }, ok);
		expect(await actions.invite(invited.event as never)).toMatchObject({ invited: 'sari@kopi.id' });
		expect(invited.api.calls[0].body).toEqual({ email: 'sari@kopi.id', role: 'view' });
		expect(await actions.invite(posted({ email: 'nope', role: 'view' }, ok).event as never)).toMatchObject({ status: 400, data: { field: 'email' } });
		expect(await actions.role(posted({ user: 'u2', role: 'viewer' }, ok).event as never)).toEqual({ changed: 'u2' });
		expect(await actions.role(posted({ user: 'u2', role: 'boss' }, ok).event as never)).toMatchObject({ status: 400 });
		expect(await actions.remove(posted({ user: 'u2' }, () => new Response("the project's starter can't be removed", { status: 409 })).event as never)).toMatchObject({ status: 409, data: { message: "the project's starter can't be removed" } });
		expect(await actions.access(posted({ access: 'members' }, ok).event as never)).toEqual({ access: 'members' });
	});

	it('gives back an invite’s link and when it runs out, or that the person was added at once (G10)', async () => {
		const sent = posted({ email: 'sari@kopi.id', role: 'prompt' }, () => json({ added: false, email: 'sari@kopi.id', role: 'prompt', path: '/invite/abc123', expires_at: '2026-11-25T08:00:00Z' }, 201));
		expect(await actions.invite(sent.event as never)).toEqual({ invited: 'sari@kopi.id', added: false, path: '/invite/abc123', expires_at: '2026-11-25T08:00:00Z' });
		const added = posted({ email: 'bima@kopi.id', role: 'view' }, () => json({ added: true, email: 'bima@kopi.id', role: 'view', path: null, expires_at: null }));
		expect(await actions.invite(added.event as never)).toEqual({ invited: 'bima@kopi.id', added: true, path: null, expires_at: null });
	});

	it('sets a variable with a proper name, and says the backend’s reason under the value', async () => {
		const ok = () => new Response(null, { status: 204 });
		const set = posted({ name: 'admin_pin', value: '1234' }, ok);
		expect(await actions.secret(set.event as never)).toEqual({ saved: 'ADMIN_PIN' });
		expect(set.api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/projects/p1/secrets/ADMIN_PIN', body: { value: '1234' } });
		expect(await actions.secret(posted({ name: '1bad', value: 'x' }, ok).event as never)).toMatchObject({ status: 400, data: { field: 'name' } });
		expect(await actions.secret(posted({ name: 'X', value: 'v' }, () => new Response("publishing isn't set up on this Nomi", { status: 503 })).event as never)).toMatchObject({ status: 503, data: { field: 'value', message: "publishing isn't set up on this Nomi" } });
		expect(await actions.unsecret(posted({ name: 'X' }, ok).event as never)).toEqual({ removed: 'X' });
	});

	it('pushes to a repository named owner/name, and shows the app or not', async () => {
		const ok = () => new Response(null, { status: 204 });
		const pushed = posted({ repo: 'mario/warung-kopi', create: 'true', private: 'true' }, ok);
		expect(await actions.github(pushed.event as never)).toEqual({ pushed: 'mario/warung-kopi' });
		expect(pushed.api.calls[0].body).toEqual({ repo: 'mario/warung-kopi', create: true, private: true });
		expect(await actions.github(posted({ repo: 'not a repo' }, ok).event as never)).toMatchObject({ status: 400, data: { field: 'repo' } });
		expect(await actions.github(posted({ repo: 'mario/x' }, () => new Response('connect GitHub first', { status: 409 })).event as never)).toMatchObject({ status: 409, data: { message: 'connect GitHub first' } });
		const shown = posted({ showcase: 'true' }, ok);
		expect(await actions.showcase(shown.event as never)).toEqual({ showcase: true });
		expect(shown.api.calls[0].body).toEqual({ showcase: true, blurb: null });
	});

	it('says what an export holds', async () => {
		const response = await summary.GET(at(() => json({ name: 'warung', files: 9, bytes: 1, database: 'none', env: [] }), { id: 'p1' }).event as never);
		expect(await response.json()).toMatchObject({ files: 9 });
	});
	it('passes the sandbox’s status, logs and heartbeat through, starts and stops it, and nothing else', async () => {
		const answer = (call: { url: string }) => (call.url.includes('/logs') ? json({ text: 'ready\n', next_offset: 6 }) : json({ runtime: 'sandbox', available: true, phase: 'running', preview_url: 'https://boat.example/p/t', error: null }));
		const status = at(answer, { id: 'p1', action: 'status' });
		expect(await (await sandbox.GET(status.event as never)).json()).toMatchObject({ phase: 'running' });
		const logs = at(answer, { id: 'p1', action: 'logs' });
		(logs.event as { url: URL }).url = new URL('http://localhost/projects/p1/sandbox/logs?offset=12');
		expect(await (await sandbox.GET(logs.event as never)).json()).toEqual({ text: 'ready\n', next_offset: 6 });
		expect(logs.api.calls[0].url).toBe('http://api.test/api/projects/p1/sandbox/logs?offset=12');
		const beat = at(answer, { id: 'p1', action: 'beat' });
		expect((await sandbox.GET(beat.event as never)).status).toBe(204);
		expect(beat.api.calls[0].url).toBe('http://api.test/api/projects/p1/runtime?runtime=sandbox');
		const start = at(() => json({}), { id: 'p1', action: 'start' });
		expect((await sandbox.POST(start.event as never)).status).toBe(204);
		expect(start.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/sandbox/start' });
		const retryStart = at(() => json({}), { id: 'p1', action: 'start' });
		(retryStart.event as { request: Request }).request = new Request('http://localhost/projects/p1/sandbox/start', { method: 'POST', body: JSON.stringify({ retry: true }) });
		expect((await sandbox.POST(retryStart.event as never)).status).toBe(204);
		expect(retryStart.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/sandbox/start?retry=true' });
		const refused = at(() => new Response('the sandbox isn’t available right now', { status: 409 }), { id: 'p1', action: 'stop' });
		const answered = await sandbox.POST(refused.event as never);
		expect([answered.status, await answered.text()]).toEqual([409, 'the sandbox isn’t available right now']);
		const other = at(answer, { id: 'p1', action: 'files' });
		expect((await sandbox.GET(other.event as never)).status).toBe(404);
		expect((await sandbox.POST(at(answer, { id: 'p1', action: 'status' }).event as never)).status).toBe(404);
		expect(other.api.calls).toEqual([]);
		const gone = at(() => new Response('', { status: 404 }), { id: 'p1', action: 'status' });
		expect((await sandbox.GET(gone.event as never)).status).toBe(503);
	});
	it('gives a private preview an address of its own, and says so when none is set up', async () => {
		const PROJECT = '11111111-2222-3333-4444-555555555555';
		const read = async (over: Record<string, unknown>) => {
			const status = at(() => json({ runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: 'https://w.sprites.app', preview_grant: null, error: null, ...over }), { id: PROJECT, action: 'status' });
			return (await sandbox.GET(status.event as never)).json();
		};
		env.PREVIEW_HOST_SUFFIX = '-preview.nomi.test';
		const own = await read({ preview_grant: 'g.1.x' });
		expect(own).toMatchObject({ preview_url: 'https://11111111222233334444555555555555-preview.nomi.test/__nomi/open?grant=g.1.x', error: null });
		expect(own).not.toHaveProperty('preview_grant');
		expect(await read({}), 'a provider with its own address is framed directly').toMatchObject({ preview_url: 'https://w.sprites.app' });
		delete env.PREVIEW_HOST_SUFFIX;
		const unset = await read({ preview_grant: 'g.1.x' });
		expect(unset.preview_url).toBeNull();
		expect(unset.error).toBeTruthy();
		expect(JSON.stringify(unset)).not.toMatch(/g\.1\.x|sprites\.app/);
	});

	it('passes on who else is here, for the page to show', async () => {
		const here = at(() => json({ me: 'u-me', people: [] }), { id: 'p1' });
		expect(await (await presence.GET(here.event as never)).json()).toEqual({ me: 'u-me', people: [] });
		expect((await presence.GET(at(() => new Response('', { status: 404 }), { id: 'p1' }).event as never)).status).toBe(503);
	});
	it('passes on the asks in line, and lets one go first with the line as it is now or why not', async () => {
		const line = { asks: [{ id: 'j1', text: 'Make it green', who: 'Mario', mine: true, state: 'running', created_at: '2026-11-14T02:14:00Z' }] };
		const answer = (call: { url: string }) => (call.url.includes('/queue') ? json(line) : json({ id: 'p1', session_id: 's1' }));
		expect(await (await queue.GET(at(answer, { id: 'p1' }).event as never)).json()).toEqual(line);
		expect((await queue.GET(at(() => new Response('', { status: 404 }), { id: 'p1' }).event as never)).status).toBe(503);
		const moved = at(answer, { id: 'p1', job: 'j1' });
		expect(await (await queueAsk.POST(moved.event as never)).json()).toEqual(line);
		expect(moved.api.calls[1]).toMatchObject({ method: 'POST', url: 'http://api.test/api/sessions/s1/queue/j1/first' });
		const late = at((call) => (call.url.endsWith('/first') ? new Response('that ask isn’t waiting any more', { status: 409 }) : json({ id: 'p1', session_id: 's1' })), { id: 'p1', job: 'j1' });
		const refused = await queueAsk.POST(late.event as never);
		expect([refused.status, await refused.json()]).toEqual([409, { message: 'that ask isn’t waiting any more' }]);
		const removed = at(answer, { id: 'p1', job: 'j2' });
		expect(await (await queueAsk.DELETE(removed.event as never)).json()).toEqual(line);
		expect(removed.api.calls[1]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/sessions/s1/queue/j2' });
		const busy = at((call) => (call.method === 'DELETE' ? new Response('that ask isn’t waiting any more', { status: 409 }) : json({ id: 'p1', session_id: 's1' })), { id: 'p1', job: 'j1' });
		const cantRemove = await queueAsk.DELETE(busy.event as never);
		expect([cantRemove.status, await cantRemove.json()]).toEqual([409, { message: 'that ask isn’t waiting any more' }]);
	});
	it('passes on the requests to publish', async () => {
		const rows = { requests: [{ id: 'r1', status: 'pending' }] };
		expect(await (await requests.GET(at(() => json(rows), { id: 'p1' }).event as never)).json()).toEqual(rows);
		expect((await requests.GET(at(() => new Response('', { status: 404 }), { id: 'p1' }).event as never)).status).toBe(503);
	});
	it('asks to publish, and answers a request, saying why not in the backend’s words', async () => {
		const asked = at(() => json({ id: 'r1' }, 201), { id: 'p1' });
		expect(await actions.ask(asked.event as never)).toEqual({ asked: true });
		expect(asked.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/deploy/requests', body: {} });
		expect(await actions.ask(at(() => new Response('you’ve already asked; it’s waiting for an admin', { status: 409 }), { id: 'p1' }).event as never)).toMatchObject({
			status: 409,
			data: { message: 'you’ve already asked; it’s waiting for an admin' },
		});
		const form = (fields: Record<string, string>, answer: Parameters<typeof at>[0]) => {
			const one = at(answer, { id: 'p1' });
			return { one, event: { ...one.event, request: new Request('http://localhost/projects/p1', { method: 'POST', body: new URLSearchParams(fields) }) } };
		};
		const approve = form({ request: 'r1', action: 'approve' }, () => json({ id: 'r1', status: 'approved' }));
		expect(await actions.answer(approve.event as never)).toEqual({ answered: 'approve' });
		expect(approve.one.api.calls[0]).toMatchObject({ url: 'http://api.test/api/projects/p1/deploy/requests/r1', body: { action: 'approve' } });
		const off = form({ request: 'r1', action: 'approve' }, () => new Response('publishing isn’t set up on this Nomi', { status: 503 }));
		expect(await actions.answer(off.event as never)).toMatchObject({ status: 503, data: { message: 'publishing isn’t set up on this Nomi' } });
		const odd = form({ request: 'r1', action: 'merge' }, () => json({}));
		expect(await actions.answer(odd.event as never)).toMatchObject({ status: 400 });
		expect(odd.one.api.calls).toEqual([]);
	});
	it('adds, checks, makes primary and removes an own domain, saying why not', async () => {
		const form = (body: Record<string, string>, answer: Parameters<typeof fakeBackend>[0]) => {
			const { api, event } = at(answer, { id: 'p1' });
			return { api, event: { ...event, request: new Request('http://localhost/projects/p1', { method: 'POST', body: new URLSearchParams(body) }) } };
		};
		const added = form({ hostname: ' WarungKopi.ID ' }, () => json({}, 201));
		expect(await actions.domainAdd(added.event as never)).toEqual({ domain: 'warungkopi.id' });
		expect(added.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/domains', body: { hostname: 'warungkopi.id' } });
		expect(await actions.domainAdd(form({ hostname: ' ' }, () => json({})).event as never)).toMatchObject({ status: 400 });
		expect(await actions.domainAdd(form({ hostname: 'x.id' }, () => new Response('your plan doesn’t include your own domains', { status: 402 })).event as never)).toMatchObject({ status: 402, data: { message: 'your plan doesn’t include your own domains' } });
		for (const [action, method, path] of [['domainCheck', 'POST', '/check'], ['domainPrimary', 'PUT', '/primary'], ['domainRemove', 'DELETE', '']] as const) {
			const done = form({ hostname: 'warungkopi.id' }, () => (method === 'DELETE' ? new Response(null, { status: 204 }) : json({})));
			expect(await actions[action](done.event as never)).toEqual({ domain: 'warungkopi.id' });
			expect(done.api.calls[0]).toMatchObject({ method, url: `http://api.test/api/projects/p1/domains/warungkopi.id${path}` });
		}
	});
	it('downloads a dump as the backend names it, from the database asked for', async () => {
		const { api, event } = at(() => new Response('-- dump', { headers: { 'content-type': 'application/sql', 'content-disposition': 'attachment; filename="warung-production-2026-11-15.sql"' } }), { id: 'p1' });
		const response = await dump.GET({ ...event, url: new URL('http://localhost/projects/p1/database/dump?source=production') } as never);
		expect([response.status, response.headers.get('content-disposition'), await response.text()]).toEqual([200, 'attachment; filename="warung-production-2026-11-15.sql"', '-- dump']);
		expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/database/dump?source=production');
		const other = at(() => new Response('-- dump'), { id: 'p1' });
		await dump.GET({ ...other.event, url: new URL('http://localhost/projects/p1/database/dump?source=everything') } as never);
		expect(other.api.calls[0].url).toBe('http://api.test/api/projects/p1/database/dump?source=development');
	});

	it('edits a row from the grid, and refuses a body that isn’t one', async () => {
		const send = (body: unknown, answer: Parameters<typeof fakeBackend>[0] = () => json({ row: { id: 7 } })) => {
			const { api, event } = at(answer, { id: 'p1' });
			const request = new Request('http://localhost/projects/p1/database/rows', { method: 'POST', body: JSON.stringify(body) });
			return { api, done: rows.POST({ ...event, request } as never) };
		};
		const ok = send({ source: 'development', schema: 'public', table: 'orders', key: { id: 7 }, changes: { status: 'picked up' } });
		const answered = await ok.done;
		expect([answered.status, await answered.json()]).toEqual([200, { row: { id: 7 } }]);
		expect(ok.api.calls[0]).toMatchObject({ method: 'PATCH', url: 'http://api.test/api/projects/p1/database/tables/public/orders/rows' });
		for (const bad of [{}, { source: 'development', schema: 'public', table: 'orders', key: [], changes: {} }, { source: 'development', schema: 1, table: 'orders', key: {}, changes: {} }, 'nope']) {
			const refused = send(bad);
			expect((await refused.done).status).toBe(400);
			expect(refused.api.calls).toEqual([]);
		}
		const reason = await send({ source: 'production', schema: 'public', table: 'orders', key: { id: 7 }, changes: { total: 'abc' } }, () => new Response('invalid input', { status: 422 })).done;
		expect([reason.status, await reason.json()]).toEqual([422, { error: 'invalid input' }]);
	});

	it('reads the Relay overview and retries failed Relay setup for the chosen environment', async () => {
		const overview = { backend: 'relay', url: 'https://relay.test/p/p1', anon_key: 'anon', tables: [], buckets: [], realtime: [], functions: null, auth: { methods: ['email'], missing_secrets: [] } };
		const read = at(() => json(overview), { id: 'p1' });
		const got = await relay.GET({ ...read.event, url: new URL('http://localhost/projects/p1/database/relay?source=production') } as never);
		expect([got.status, await got.json()]).toEqual([200, overview]);
		expect(read.api.calls[0].url).toBe('http://api.test/api/projects/p1/relay?source=production');

		const retried = at(() => new Response(null, { status: 202 }), { id: 'p1' });
		const res = await relay.POST({ ...retried.event, url: new URL('http://localhost/projects/p1/database/relay?source=development') } as never);
		expect([res.status, await res.json()]).toEqual([202, { ok: true }]);
		expect(retried.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/relay/retry?source=development' });

		const failed = at(() => new Response('relay unreachable', { status: 503 }), { id: 'p1' });
		const err = await relay.GET({ ...failed.event, url: new URL('http://localhost/projects/p1/database/relay?source=other') } as never);
		expect([err.status, await err.json()]).toEqual([503, { error: 'relay unreachable', status: 503 }]);
		expect(failed.api.calls[0].url).toBe('http://api.test/api/projects/p1/relay?source=development');
	});

	it('auto-configures the shared dev database via POST /projects/[id]/database/autoconfig', async () => {
		const ok = at(() => json({ connected: true, already_connected: false, url: 'https://dev-relay.test' }), { id: 'p1' });
		const res = await autoconfig.POST(ok.event as never);
		expect([res.status, await res.json()]).toEqual([200, { connected: true, already_connected: false, url: 'https://dev-relay.test' }]);
		expect(ok.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/relay/autoconfig' });
	});

	it('runs SQL queries and rejects empty input', async () => {
		const send = (body: unknown, answer: Parameters<typeof fakeBackend>[0] = () => json({ columns: ['id'], rows: [[1]], truncated: false, rows_affected: null, took_ms: 4 })) => {
			const { api, event } = at(answer, { id: 'p1' });
			const request = new Request('http://localhost/projects/p1/database/query', { method: 'POST', body: JSON.stringify(body) });
			return { api, done: query.POST({ ...event, request } as never) };
		};

		const empty = send({ sql: '   ', source: 'development' });
		expect((await empty.done).status).toBe(400);
		expect(empty.api.calls).toEqual([]);

		const ok = send({ sql: 'SELECT id FROM orders LIMIT 1', source: 'production' });
		const answered = await ok.done;
		expect([answered.status, await answered.json()]).toEqual([200, { columns: ['id'], rows: [[1]], truncated: false, rows_affected: null, took_ms: 4 }]);
		expect(ok.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/projects/p1/database/query',
			body: { sql: 'SELECT id FROM orders LIMIT 1', source: 'production' },
		});

		const bad = send({ sql: 'SELECT * FROM nope', source: 'development' }, () => new Response('relation "nope" does not exist', { status: 400 }));
		const err = await bad.done;
		expect([err.status, await err.json()]).toEqual([400, { error: 'relation "nope" does not exist' }]);
	});

	it('a new project waits for three answers, not twenty', async () => {
		let releaseSlow!: () => void;
		const hold = new Promise<void>((resolve) => {
			releaseSlow = resolve;
		});
		const { event } = at(async (call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'New project', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 0, status: 'building' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [{ id: 'm1', role: 'user', content: 'Build a cashier app', created_at: '2026-12-30T00:00:00Z' }] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: true, state: 'none', phase: 'idle', preview_url: null, error: null });
			await hold;
			return new Response('', { status: 404 });
		}, { id: 'p1' });

		const loaded = await Promise.race([
			load(event as never),
			new Promise<never>((_, reject) => setTimeout(() => reject(new Error('load waited for deferred endpoints')), 300)),
		]);
		expect(loaded).toMatchObject({ title: 'New project', sandbox: true, deploy: null, address: null, people: null, secrets: null });
		releaseSlow();
		await (loaded as { extras?: Promise<unknown> }).extras;
	});

	it('a slow hosting or model service does not hold up a new project', async () => {
		let releaseSlow!: () => void;
		const hold = new Promise<void>((resolve) => {
			releaseSlow = resolve;
		});
		const { event } = at(async (call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'New project', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 0, status: 'planning' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: true, state: 'none', phase: 'idle', preview_url: null, error: null });
			if (call.url.endsWith('/api/projects/p1/deploy') || call.url.endsWith('/api/projects/p1/domain') || call.url.endsWith('/api/llm/model-options')) {
				await hold;
				return json({ groups: [], current: null });
			}
			return new Response('', { status: 404 });
		}, { id: 'p1' });

		const loaded = await Promise.race([
			load(event as never),
			new Promise<never>((_, reject) => setTimeout(() => reject(new Error('slow hosting or model service blocked load')), 300)),
		]);
		expect(loaded).toMatchObject({ deploy: null, address: null, models: { groups: [], current: null } });
		releaseSlow();
		await (loaded as { extras?: Promise<unknown> }).extras;
	});

	it('how publishing stands doesn’t wait for a new project’s other details', async () => {
		let release!: () => void;
		const slow = new Promise<void>((resolve) => (release = resolve));
		const overview = { available: true, role: 'admin', publishes: [] };
		const asked: string[] = [];
		const { event } = at(async (call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'New project', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 0, status: 'building' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/deploy')) {
				asked.push(call.url);
				return json(overview);
			}
			if (call.url.endsWith('/api/llm/model-options')) {
				await slow;
				return json({ groups: [], current: null });
			}
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		const loaded = (await load(event as never)) as { deployReady?: Promise<unknown>; extras?: Promise<{ deploy: unknown }> };
		expect(await loaded.deployReady).toMatchObject(overview);
		release();
		expect((await loaded.extras)?.deploy).toMatchObject(overview);
		expect(asked).toHaveLength(1);
	});

	it('people, address and secrets are there after the page shows', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'New project', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 0, status: 'building' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: true, state: 'none', phase: 'idle', preview_url: null, error: null });
			if (call.url.endsWith('/api/projects/p1/members')) return json({ me: 'u1', access: 'org', role: 'admin', members: [{ user_id: 'u1', name: 'Mario', email: 'm@nomi.build', role: 'admin' }], invites: [] });
			if (call.url.endsWith('/api/projects/p1/domain')) return json({ subdomain: 'kasir', url: 'https://kasir.nomi.app', base_domain: 'nomi.app' });
			if (call.url.endsWith('/api/projects/p1/secrets')) return json({ available: true, secrets: [{ name: 'MIDTRANS_KEY', updated_at: '2026-12-30T00:00:00Z' }] });
			if (call.url.endsWith('/api/llm/model-options')) return json({ groups: [{ source: 'nomi', label: 'Nomi', models: [{ key: 'deepseek', label: 'DeepSeek', enabled: true }] }], current: { key: 'deepseek', label: 'DeepSeek' } });
			return new Response('', { status: 404 });
		}, { id: 'p1' });

		const loaded = (await load(event as never)) as {
			people: unknown;
			address: unknown;
			secrets: unknown;
			extras?: Promise<{ people: unknown; address: unknown; secrets: unknown; models: { current: { key: string } | null } }>;
		};
		expect(loaded.people).toBeNull();
		expect(loaded.address).toBeNull();
		expect(loaded.secrets).toBeNull();
		const extras = await loaded.extras;
		expect(extras?.people).toMatchObject({ me: 'u1', role: 'admin' });
		expect(extras?.address).toMatchObject({ subdomain: 'kasir' });
		expect(extras?.secrets).toMatchObject({ available: true });
		expect(extras?.models.current?.key).toBe('deepseek');
	});

	it.each([
		['retry', null, null],
		['cooling_down', { available: false, unavailable_reason: 'cooling_down', error: 'provider failed' }, 'provider failed'],
		['allowance_exceeded', { available: false, unavailable_reason: 'allowance_exceeded', error: null }, null],
		['active', { available: true, error: null }, null],
	])('a new project knows its sandbox is %s as soon as it opens', async (sandboxState, status, sandboxError) => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'New project', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 0, status: 'building' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return status ? json({ runtime: 'sandbox', state: 'none', phase: 'idle', preview_url: null, ...status }) : new Response('', { status: 503 });
			return new Response('', { status: 404 });
		}, { id: 'p1' });
		expect((await load(event as never)) as object).toMatchObject({ sandbox: sandboxState === 'active', sandboxState, sandboxError, deviceRun: false });
	});

	it('a project that has a version still loads everything', async () => {
		const { event } = at((call) => {
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 2, status: 'ready' });
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: null, error: null });
			if (call.url.endsWith('/api/projects/p1/members')) return json({ me: 'u1', access: 'org', role: 'admin', members: [], invites: [] });
			if (call.url.endsWith('/api/projects/p1/domain')) return json({ subdomain: 'kasir', url: 'https://kasir.nomi.app', base_domain: 'nomi.app' });
			if (call.url.endsWith('/api/projects/p1/secrets')) return json({ available: true, secrets: [] });
			if (call.url.endsWith('/api/projects/p1/deploy')) return json({ available: true, role: 'admin', publishes: [] });
			return new Response('', { status: 404 });
		}, { id: 'p1' });

		const loaded = (await load(event as never)) as {
			people: unknown;
			address: unknown;
			secrets: unknown;
			deploy: unknown;
		};
		expect(loaded.people).toMatchObject({ me: 'u1' });
		expect(loaded.address).toMatchObject({ subdomain: 'kasir' });
		expect(loaded.secrets).toMatchObject({ available: true });
		expect(loaded.deploy).toMatchObject({ available: true });
	});

	it('caps concurrent backend fetches at 6 and avoids duplicate /api/projects reads when opening a built project', async () => {
		let inFlight = 0;
		let peak = 0;
		let projectsCalls = 0;
		const { event } = at(async (call) => {
			inFlight += 1;
			peak = Math.max(peak, inFlight);
			await new Promise((resolve) => setTimeout(resolve, 5));
			inFlight -= 1;
			if (call.url.endsWith('/api/projects/p1')) return json({ id: 'p1', name: 'Kasir Kopi', kind: 'web', session_id: 's1', files: [], stack: 'sveltekit', version: 2, status: 'ready' });
			if (call.url.endsWith('/api/projects')) {
				projectsCalls += 1;
				return json({ projects: [{ id: 'p1', name: 'Kasir Kopi', deploy_url: 'https://kasir.nomi.app', deploys_count: 1 }], base_domain: 'nomi.app' });
			}
			if (call.url.includes('/api/sessions/s1/messages')) return json({ messages: [] });
			if (call.url.endsWith('/api/projects/p1/sandbox')) return json({ runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: null, error: null });
			return new Response('', { status: 404 });
		}, { id: 'p1' });

		await load(event as never);
		expect(projectsCalls).toBe(1);
		expect(peak).toBeLessThanOrEqual(6);
	});
});

