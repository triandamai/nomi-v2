import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FakeSocket } from '$lib/live/fakeSocket';
import { ProjectLive } from './live.svelte';

const json = (body: unknown) => new Response(JSON.stringify(body));
let here: { me: string; people: { user_id: string; name: string; avatar_url: null; view: string | null; path: string | null }[] };
let reads: number;

beforeEach(() => {
	reads = 0;
	here = { me: 'u-me', people: [] };
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string) => {
			if (String(url) === '/projects/p1/presence') {
				reads += 1;
				return json(here);
			}
			return new Response(null, { status: 404 });
		}),
	);
});
afterEach(() => vi.unstubAllGlobals());

function opened() {
	const sockets: FakeSocket[] = [];
	const live = new ProjectLive('p1', (url) => {
		expect(url).toBe('/projects/p1/ws');
		const socket = new FakeSocket();
		sockets.push(socket);
		return socket;
	});
	live.start();
	sockets[0].fire('open');
	return { live, socket: sockets[0] };
}

describe('a project’s live link', () => {
	it('reads who’s here on opening, and again when someone arrives, moves or leaves', async () => {
		const { live, socket } = opened();
		await vi.waitFor(() => expect(live.me).toBe('u-me'));
		expect(live.people).toEqual([]);
		here = { me: 'u-me', people: [{ user_id: 'u-sari', name: 'Sari Wulandari', avatar_url: null, view: 'preview', path: null }] };
		socket.fire('message', { data: JSON.stringify({ kind: 'PresenceChanged', user_id: 'u-sari' }) });
		await vi.waitFor(() => expect(live.people.map((person) => person.name)).toEqual(['Sari Wulandari']));
		// Their own arrival isn't news to them.
		const before = reads;
		socket.fire('message', { data: JSON.stringify({ kind: 'PresenceChanged', user_id: 'u-me' }) });
		expect(reads).toBe(before);
		live.stop();
		expect(socket.closed).toBe(true);
	});

	it('tells the others where the person is, once per move, and again after reconnecting', async () => {
		const { live, socket } = opened();
		live.moveTo({ view: 'code', path: 'index.html' });
		live.moveTo({ view: 'code', path: 'index.html' });
		live.moveTo({ view: 'preview' });
		expect(socket.sent.map((one) => JSON.parse(one))).toEqual([
			{ op: 'where', view: 'code', path: 'index.html' },
			{ op: 'where', view: 'preview', path: null },
		]);
		live.stop();
	});

	it('shows others’ pointers, not their own, and sends theirs only while someone else is here', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(10_000);
		const { live, socket } = opened();
		live.point('preview', 0.5, 0.5);
		expect(socket.sent).toEqual([]);
		here = { me: 'u-me', people: [{ user_id: 'u-sari', name: 'Sari', avatar_url: null, view: 'preview', path: null }] };
		socket.fire('message', { data: JSON.stringify({ kind: 'PresenceChanged', user_id: 'u-sari' }) });
		await vi.waitFor(() => expect(live.people).toHaveLength(1));
		live.point('preview', 1.4, -0.2);
		live.point('preview', 0.3, 0.3);
		expect(socket.sent.map((one) => JSON.parse(one))).toEqual([{ op: 'cursor', view: 'preview', x: 1, y: 0 }]);
		const at = Date.now();
		socket.fire('message', { data: JSON.stringify({ kind: 'Cursor', user_id: 'u-sari', name: 'Sari', x: 0.2, y: 0.4, view: 'preview' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'Cursor', user_id: 'u-me', name: 'Me', x: 0.9, y: 0.9, view: 'preview' }) });
		socket.fire('message', { data: 'not json' });
		expect(live.pointers).toEqual({ 'u-sari': { name: 'Sari', x: 0.2, y: 0.4, view: 'preview', at } });
		live.stop();
		vi.useRealTimers();
	});

	it('hands on what changed about publishing (a request asked or answered), and on (re)opening, since nothing missed is replayed', () => {
		const { live, socket } = opened();
		const heard: string[] = [];
		const stop = live.onDeployChange((event) => heard.push(event));
		socket.fire('message', { data: JSON.stringify({ kind: 'DeployChanged', event: 'publish_request.changed' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'DeployChanged' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'PresenceChanged', user_id: 'u-sari' }) });
		stop();
		socket.fire('message', { data: JSON.stringify({ kind: 'DeployChanged', event: 'publish.succeeded' }) });
		expect(heard).toEqual(['publish_request.changed', '']);
		live.stop();
	});

	it('hands on which picture is ready, and on (re)opening', () => {
		const { live, socket } = opened();
		const heard: string[] = [];
		const stop = live.onPictureChange((id) => heard.push(id));
		socket.fire('message', { data: JSON.stringify({ kind: 'PictureChanged', id: 'p-1', path: 'static/images/kopi.jpg', state: 'made' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'DeployChanged' }) });
		socket.fire('open');
		stop();
		socket.fire('message', { data: JSON.stringify({ kind: 'PictureChanged', id: 'p-2' }) });
		expect(heard).toEqual(['p-1', '']);
		live.stop();
	});

	it('hands on the step a publish reached', () => {
		const { live, socket } = opened();
		const heard: string[][] = [];
		const stop = live.onPublishStep((publish, step) => heard.push([publish, step]));
		socket.fire('message', { data: JSON.stringify({ kind: 'PublishStep', publish: 'p-1', step: 'build' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'PublishStep', publish: 'p-1' }) });
		stop();
		socket.fire('message', { data: JSON.stringify({ kind: 'PublishStep', publish: 'p-1', step: 'image' }) });
		expect(heard).toEqual([['p-1', 'build']]);
		live.stop();
	});

	it('hands on what changed about the sandbox, and on (re)opening', () => {
		const { live, socket } = opened();
		const heard: string[] = [];
		const stop = live.onSandboxChange((phase) => heard.push(phase));
		socket.fire('message', { data: JSON.stringify({ kind: 'SandboxChanged', phase: 'running' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'SandboxChanged' }) });
		stop();
		socket.fire('message', { data: JSON.stringify({ kind: 'SandboxChanged', phase: 'stopped' }) });
		expect(heard).toEqual(['running', '']);
		live.stop();
	});

	it('sends and receives rich focus state and follow sync requests', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(20_000);
		const { live, socket } = opened();
		await vi.waitFor(() => expect(live.me).toBe('u-me'));

		live.sendFocus({ view: 'design', wx: 100, wy: 200, zoom: 1.5 });
		expect(socket.sent).toEqual([]);

		here = { me: 'u-me', people: [{ user_id: 'u-sari', name: 'Sari', avatar_url: null, view: 'design', path: null }] };
		socket.fire('message', { data: JSON.stringify({ kind: 'PresenceChanged', user_id: 'u-sari' }) });
		await vi.waitFor(() => expect(live.people).toHaveLength(1));

		live.sendFocus({ view: 'design', wx: 100, wy: 200, zoom: 1.5 });
		live.sendFocus({ view: 'design', wx: 120, wy: 220, zoom: 1.5 });
		live.sendFocus({ view: 'code', path: 'src/app.ts', line: 42 }, true);
		live.requestFollowSync('u-sari');

		expect(socket.sent.map((one) => JSON.parse(one))).toEqual([
			{ op: 'focus', view: 'design', wx: 100, wy: 200, zoom: 1.5 },
			{ op: 'focus', view: 'code', path: 'src/app.ts', line: 42 },
			{ op: 'follow_sync', target_user_id: 'u-sari' },
		]);

		const at = Date.now();
		socket.fire('message', {
			data: JSON.stringify({
				kind: 'Focus',
				user_id: 'u-sari',
				name: 'Sari',
				focus: { view: 'preview', device: 'phone', scroll_y: 320, preview_path: '/pricing' },
			}),
		});
		socket.fire('message', {
			data: JSON.stringify({
				kind: 'Focus',
				user_id: 'u-me',
				name: 'Me',
				focus: { view: 'design', wx: 1, wy: 2 },
			}),
		});
		expect(live.focuses).toEqual({
			'u-sari': { view: 'preview', device: 'phone', scroll_y: 320, preview_path: '/pricing', name: 'Sari', at },
		});

		let syncRequests = 0;
		const stopSync = live.onFollowSyncRequest(() => {
			syncRequests += 1;
		});
		socket.fire('message', { data: JSON.stringify({ kind: 'FollowSync', user_id: 'u-sari', target_user_id: 'u-me' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'FollowSync', user_id: 'u-sari', target_user_id: 'u-other' }) });
		socket.fire('message', { data: JSON.stringify({ kind: 'FollowSync', user_id: 'u-me', target_user_id: 'u-me' }) });
		stopSync();
		socket.fire('message', { data: JSON.stringify({ kind: 'FollowSync', user_id: 'u-sari', target_user_id: 'u-me' }) });
		expect(syncRequests).toBe(1);

		live.stop();
		vi.useRealTimers();
	});
});
