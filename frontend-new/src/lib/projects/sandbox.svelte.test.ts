import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { m } from '$lib/paraglide/messages';
import { SandboxRuntime } from './sandbox.svelte';

const SECRET = 'https://p1-preview.nomi.test/__nomi/open?grant=s3cr3t';
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });

type Status = { runtime: string; available: boolean; state: string; phase: string; preview_url: string | null; error: string | null; preview_ready?: boolean };
let status: Status;
let logs: (offset: number) => { text: string; next_offset: number };
let requests: { path: string; method: string; retry?: boolean }[];

beforeEach(() => {
	vi.useFakeTimers();
	requests = [];
	status = { runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: SECRET, error: null };
	logs = (offset) => ({ text: '', next_offset: offset });
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string, init?: RequestInit) => {
			const path = String(url).replace('/projects/p1/sandbox/', '');
			requests.push({ path, method: init?.method ?? 'GET', retry: init?.body ? JSON.parse(String(init.body)).retry === true : false });
			if (path === 'status') return json(status);
			if (path.startsWith('logs')) return json(logs(Number(new URLSearchParams(path.split('?')[1]).get('offset'))));
			return new Response(null, { status: 204 });
		}),
	);
});

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
});

const count = (path: string, method = 'GET') => requests.filter((one) => one.path.split('?')[0] === path && one.method === method).length;

describe('the sandbox runtime', () => {
	it('waits for the crew’s first build before starting the sandbox, then starts it', async () => {
		status = { ...status, state: 'none', phase: 'idle', preview_url: null, preview_ready: false };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.phase, 'nothing to preview yet').toBe('building');
		expect(count('start', 'POST')).toBe(0);
		status = { ...status, preview_ready: true };
		await runtime.onSandboxChange();
		expect(count('start', 'POST'), 'the first build is done: it starts on its own').toBe(1);
		expect(runtime.phase).toBe('waking');
		runtime.stop();
	});

	it('reopening a project whose sandbox stopped, or is still stopping, wakes it and says so', async () => {
		for (const phase of ['stopped', 'stopping']) {
			requests = [];
			// The backend still answers with where the sandbox is until its worker picks the start up.
			status = { ...status, state: phase, phase, preview_url: null };
			const runtime = new SandboxRuntime('p1');
			await runtime.start();
			expect(count('start', 'POST'), phase).toBe(1);
			expect(runtime.phase, `${phase}: it was asked to start, so it is waking`).toBe('waking');
			const reads = count('status');
			await runtime.onSandboxChange();
			expect(count('status')).toBeGreaterThan(reads);
			expect(runtime.phase, `${phase}: still waking on the next read`).toBe('waking');
			expect(count('start', 'POST'), phase).toBe(1);
			status = { ...status, state: 'running', phase: 'running', preview_url: SECRET };
			await runtime.onSandboxChange();
			expect(runtime.phase, phase).toBe('running');
			runtime.stop();
		}
	});

	it.each([
		['none', 'idle', true],
		['gone', 'idle', true],
		['stopped', 'stopped', false],
		['stopping', 'stopping', false],
	])('knows whether opening the project makes its environment or continues it (%s)', async (state, phase, creating) => {
		status = { ...status, state, phase, preview_url: null };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect([runtime.phase, runtime.creating]).toEqual(['waking', creating]);
		status = { ...status, state: creating ? 'creating' : 'starting', phase: 'waking' };
		await runtime.onSandboxChange();
		status = { ...status, state: 'starting', phase: 'waking' };
		await runtime.onSandboxChange();
		expect([runtime.phase, runtime.creating], 'the same words until it is up').toEqual(['waking', creating]);
		status = { ...status, state: 'running', phase: 'running', preview_url: SECRET };
		await runtime.onSandboxChange();
		expect([runtime.phase, runtime.creating]).toEqual(['running', false]);
		runtime.stop();
	});

	it('shows a running sandbox’s preview and keeps it awake while open', async () => {
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect([runtime.phase, runtime.previewUrl]).toEqual(['running', SECRET]);
		expect(count('beat')).toBe(1);
		await vi.advanceTimersByTimeAsync(20_000);
		expect(count('beat')).toBe(2);
		expect(count('start', 'POST')).toBe(0);
		runtime.stop();
		const after = requests.length;
		await vi.advanceTimersByTimeAsync(120_000);
		expect(requests.length).toBe(after);
		expect(count('stop', 'POST')).toBe(0);
	});

	it('wakes an idle sandbox once, and follows it until its preview is up', async () => {
		status = { ...status, state: 'none', phase: 'idle', preview_url: null };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await runtime.start();
		expect(count('start', 'POST')).toBe(1);
		expect(runtime.phase).toBe('waking');
		status = { ...status, state: 'running', phase: 'running', preview_url: null };
		await runtime.onSandboxChange();
		expect(runtime.phase).toBe('starting');
		status = { ...status, preview_url: SECRET };
		await runtime.onSandboxChange();
		expect([runtime.phase, runtime.previewUrl]).toEqual(['running', SECRET]);
		expect(count('beat')).toBe(1);
		runtime.stop();
	});

	const goes = async (runtime: SandboxRuntime, phase: string, more: Partial<Status> = {}) => {
		status = { ...status, state: phase, phase, preview_url: phase === 'running' ? SECRET : null, error: null, ...more };
		await runtime.onSandboxChange();
	};

	it('starts a stopped app again by itself while the workspace is open', async () => {
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await goes(runtime, 'stopped');
		expect(count('start', 'POST')).toBe(1);
		expect(runtime.phase).toBe('waking');
		runtime.stop();
	});

	it('leaves a stopped app asleep while nobody looks at the tab, and wakes it when they are back', async () => {
		const hidden = vi.spyOn(document, 'hidden', 'get').mockReturnValue(true);
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await goes(runtime, 'stopped');
		expect(count('start', 'POST')).toBe(0);
		expect(runtime.phase).toBe('stopped');
		hidden.mockReturnValue(false);
		document.dispatchEvent(new Event('visibilitychange'));
		await vi.advanceTimersByTimeAsync(0);
		expect(count('start', 'POST')).toBe(1);
		runtime.stop();
		hidden.mockRestore();
	});

	it('tries twice before it says why the app failed, then again when asked', async () => {
		status = { ...status, state: 'error', phase: 'error', preview_url: null, error: 'npm install failed' };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await goes(runtime, 'waking');
		expect(runtime.phase).toBe('waking');
		await goes(runtime, 'error', { error: 'npm install failed' });
		expect(count('start', 'POST')).toBe(2);
		await goes(runtime, 'waking');
		await goes(runtime, 'error', { error: 'npm install failed' });
		expect(count('start', 'POST'), 'twice is enough: now the person sees the reason').toBe(2);
		expect([runtime.phase, runtime.error]).toEqual(['failed', 'npm install failed']);
		status = { ...status, state: 'running', phase: 'running', preview_url: SECRET, error: null };
		await runtime.retry();
		expect(count('start', 'POST')).toBe(3);
		expect([runtime.phase, runtime.error]).toEqual(['running', null]);
		runtime.stop();
	});

	it('counts again from zero once the app has run for a while', async () => {
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		for (let night = 1; night <= 4; night++) {
			await vi.advanceTimersByTimeAsync(60_000);
			await goes(runtime, 'stopped');
			expect(count('start', 'POST')).toBe(night);
			await goes(runtime, 'running');
		}
		await goes(runtime, 'stopped');
		await goes(runtime, 'running');
		await goes(runtime, 'stopped');
		expect(runtime.phase, 'it stops as soon as it runs: starting it for ever helps nobody').toBe('stopped');
		runtime.stop();
	});

	it('fails with the backend’s reason when the sandbox can’t start', async () => {
		status = { ...status, state: 'none', phase: 'idle', preview_url: null };
		vi.mocked(fetch).mockImplementation(async (url, init) => {
			const path = String(url).replace('/projects/p1/sandbox/', '');
			if (init?.method === 'POST') return new Response('the sandbox isn’t available right now', { status: 409 });
			return path === 'status' ? json(status) : new Response(null, { status: 204 });
		});
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect([runtime.phase, runtime.error]).toEqual(['failed', 'the sandbox isn’t available right now']);
		runtime.stop();
	});

	it('appends the log from the offset it left off at', async () => {
		logs = (offset) => (offset === 0 ? { text: '$ npm run dev\n', next_offset: 14 } : offset === 14 ? { text: 'ready\n', next_offset: 20 } : { text: '', next_offset: offset });
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.log).toBe('$ npm run dev\n');
		await runtime.onSandboxChange();
		expect(runtime.log).toBe('$ npm run dev\nready\n');
		expect(requests.map((one) => one.path)).toContain('logs?offset=14');
		runtime.stop();
	});

	it('never puts the preview address anywhere but its own field', async () => {
		const spies = (['log', 'info', 'warn', 'error', 'debug'] as const).map((key) => vi.spyOn(console, key).mockImplementation(() => {}));
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.previewUrl).toBe(SECRET);
		expect(runtime.log).not.toContain('s3cr3t');
		expect(runtime.error ?? '').not.toContain('s3cr3t');
		expect(requests.some((one) => one.path.includes('s3cr3t'))).toBe(false);
		for (const spy of spies) expect(JSON.stringify(spy.mock.calls)).not.toContain('s3cr3t');
		runtime.stop();
	});

	it('doesn’t read the same offset twice when a change lands during a slow read', async () => {
		let release: () => void = () => {};
		const gate = new Promise<void>((resolve) => (release = resolve));
		let served = 0;
		vi.mocked(fetch).mockImplementation(async (url) => {
			const path = String(url).replace('/projects/p1/sandbox/', '');
			if (path === 'status') return json(status);
			if (path.startsWith('logs')) {
				served += 1;
				await gate;
				return json({ text: 'once\n', next_offset: 5 });
			}
			return new Response(null, { status: 204 });
		});
		const runtime = new SandboxRuntime('p1');
		const started = runtime.start();
		const changed = runtime.onSandboxChange();
		release();
		await started;
		await changed;
		expect(served).toBe(1);
		expect(runtime.log).toBe('once\n');
		runtime.stop();
	});

	it('keeps asking while it wakes, so a missed event never leaves it loading for ever', async () => {
		status = { ...status, state: 'stopped', phase: 'stopped', preview_url: null };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.phase).toBe('waking');
		status = { ...status, state: 'running', phase: 'running', preview_url: SECRET };
		await vi.advanceTimersByTimeAsync(5_000);
		await vi.waitFor(() => expect([runtime.phase, runtime.previewUrl]).toEqual(['running', SECRET]));
		const reads = count('status');
		await vi.advanceTimersByTimeAsync(60_000);
		expect(count('status'), 'once it runs there is nothing to ask').toBe(reads);
		runtime.stop();
	});

	it('says so when waking gets nowhere, keeps trying, and shows the app if it still comes up', async () => {
		status = { ...status, state: 'starting', phase: 'waking', preview_url: null, error: 'sprite_start_failed' };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await vi.advanceTimersByTimeAsync(100_000);
		expect(runtime.phase).toBe('waking');
		await vi.advanceTimersByTimeAsync(30_000);
		expect(runtime.phase).toBe('failed');
		expect(runtime.error).toBe(m.sandbox_slow_body());
		const starts = count('start', 'POST');
		await vi.advanceTimersByTimeAsync(60_000);
		expect([runtime.phase, count('start', 'POST')], 'it stays said, and nothing is started behind it').toEqual(['failed', starts]);
		await runtime.retry();
		expect([runtime.phase, runtime.error]).toEqual(['waking', null]);
		await vi.advanceTimersByTimeAsync(130_000);
		expect(runtime.phase).toBe('failed');
		status = { ...status, state: 'running', phase: 'running', preview_url: SECRET, error: null };
		await vi.advanceTimersByTimeAsync(5_000);
		await vi.waitFor(() => expect([runtime.phase, runtime.error]).toEqual(['running', null]));
		runtime.stop();
	});

	it('opens the project once the status can be read, when the first read failed', async () => {
		let down = true;
		const answer = vi.mocked(fetch).getMockImplementation()!;
		vi.mocked(fetch).mockImplementation(async (url, init) => (down && String(url).endsWith('/status') ? new Response(null, { status: 503 }) : answer(url, init)));
		status = { ...status, state: 'none', phase: 'idle', preview_url: null };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.phase).toBe('loading');
		down = false;
		await vi.advanceTimersByTimeAsync(5_000);
		await vi.waitFor(() => expect([runtime.phase, count('start', 'POST')]).toEqual(['waking', 1]));
		runtime.stop();
	});

	it('gives a slow start its time while its log still moves', async () => {
		let line = 0;
		logs = (offset) => ({ text: `step ${(line += 1)}\n`, next_offset: offset + 7 });
		status = { ...status, state: 'starting', phase: 'waking', preview_url: null };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		await vi.advanceTimersByTimeAsync(300_000);
		expect(runtime.phase).toBe('waking');
		runtime.stop();
	});

	it('listens to MQTT sandbox changes via listen()', async () => {
		let listener: ((phase: string) => void) | null = null;
		const subscribe = (fn: (phase: string) => void) => {
			listener = fn;
			return () => {
				listener = null;
			};
		};
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		const unlisten = runtime.listen(subscribe);
		expect(listener).not.toBeNull();
		const reads = count('status');
		listener!('running');
		await vi.waitFor(() => expect(count('status')).toBeGreaterThan(reads));
		unlisten();
		expect(listener).toBeNull();
		runtime.stop();
	});

	it('re-checks status and wakes a cold sandbox when a running tab returns to the foreground', async () => {
		const hidden = vi.spyOn(document, 'hidden', 'get').mockReturnValue(true);
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.phase).toBe('running');
		status = { ...status, state: 'stopped', phase: 'stopped', preview_url: null };
		hidden.mockReturnValue(false);
		document.dispatchEvent(new Event('visibilitychange'));
		await vi.waitFor(() => expect(count('start', 'POST')).toBe(1));
		expect(runtime.phase).toBe('waking');
		runtime.stop();
		hidden.mockRestore();
	});

	it('wakes a stopped sandbox with retry=true on ensureAwake even after auto-restarts ran out', async () => {
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		for (let i = 0; i < 3; i++) {
			await goes(runtime, 'stopped');
			if (i < 2) await goes(runtime, 'running');
		}
		expect(runtime.phase).toBe('stopped');
		const before = requests.filter((r) => r.method === 'POST').length;
		await runtime.ensureAwake();
		const retryStarts = requests.filter((r) => r.method === 'POST' && r.path === 'start' && r.retry);
		expect(retryStarts.length).toBe(1);
		expect(requests.filter((r) => r.method === 'POST').length).toBe(before + 1);
		expect(runtime.phase).toBe('waking');
		runtime.stop();
	});

	it('refreshes and wakes a stale running sandbox on ensureAwake', async () => {
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		expect(runtime.phase).toBe('running');
		status = { ...status, state: 'stopped', phase: 'stopped', preview_url: null };
		await runtime.ensureAwake();
		expect(count('start', 'POST')).toBe(1);
		expect(runtime.phase).toBe('waking');
		runtime.stop();
	});

	it('sends retry=true when retry() is called', async () => {
		status = { ...status, state: 'error', phase: 'error', preview_url: null, error: 'provider failed' };
		const runtime = new SandboxRuntime('p1');
		await runtime.start();
		requests = [];
		status = { ...status, state: 'stopped', phase: 'stopped', preview_url: null, error: null };
		await runtime.retry();
		expect(requests.some((r) => r.method === 'POST' && r.path === 'start' && r.retry)).toBe(true);
		runtime.stop();
	});
});
