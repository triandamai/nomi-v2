import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SearchHit } from '$lib/search';
import { opening } from '$lib/projects/opening.svelte';
import { MemberStore, type MemberData } from './memberStore.svelte';

const mocks = vi.hoisted(() => ({
	goto: vi.fn(),
	invalidate: vi.fn(),
	deserialize: vi.fn(),
	startChat: vi.fn(),
}));

vi.mock('$app/navigation', () => ({ goto: mocks.goto, invalidate: mocks.invalidate }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/') } }));
vi.mock('$app/forms', () => ({ deserialize: mocks.deserialize }));
vi.mock('$lib/chat/start', () => ({ startChat: mocks.startChat }));

const baseData: MemberData = {
	person: { name: 'Budi Santoso', firstName: 'Budi' },
	usage: null,
	theme: 'light',
	unread: 0,
	workspaces: [
		{ id: 'org-1', name: 'Personal', tone: 'plain', meta: 'Owner · only you · 1 project', chosen: true },
		{ id: 'org-2', name: 'Warung Kopi Team', tone: 'teal', meta: 'Admin · 3 members · 2 projects', chosen: false },
	],
	projectsWorkspace: { id: 'org-1', name: 'Personal' },
	threads: [],
	projects: [],
	models: { groups: [], current: null },
	showcase: { items: [], failed: false },
	crew: [],
	chat: { enterSends: true, startsWith: null },
	streamLoading: false,
};

const chat = (title: string): SearchHit => ({ kind: 'chat', id: title, title, snippet: null, session_id: title, updated_at: '2026-12-14T09:00:00Z' });

describe('MemberStore search', () => {
	const answers = new Map<string, (response: Response) => void>();

	beforeEach(() => {
		vi.useFakeTimers();
		answers.clear();
		vi.stubGlobal(
			'fetch',
			vi.fn((url: string) => new Promise<Response>((resolve) => answers.set(new URL(url, 'http://localhost').searchParams.get('q') ?? '', resolve))),
		);
	});

	afterEach(() => {
		vi.useRealTimers();
		vi.unstubAllGlobals();
		vi.clearAllMocks();
	});

	it('lets go of an answer for what is no longer typed, and shows the one for what is', async () => {
		const store = new MemberStore(baseData);

		store.lookUp('Okt');
		await vi.advanceTimersByTimeAsync(250);
		store.lookUp('Oktober');
		answers.get('Okt')?.(Response.json({ results: [chat('Okt draft')] }));
		await vi.advanceTimersByTimeAsync(0);
		expect(store.found).toBeNull();
		expect(store.searching).toBe(true);

		await vi.advanceTimersByTimeAsync(250);
		answers.get('Oktober')?.(Response.json({ results: [chat('Budget belanja Oktober')] }));
		await vi.advanceTimersByTimeAsync(0);
		expect(store.searching).toBe(false);
		expect(store.found?.[0].rows.map((row) => row.title)).toEqual(['Budget belanja Oktober']);
	});

	it('says the search failed when the answer for what is typed fails', async () => {
		const store = new MemberStore(baseData);

		store.lookUp('Oktober');
		await vi.advanceTimersByTimeAsync(250);
		answers.get('Oktober')?.(new Response(null, { status: 502 }));
		await vi.advanceTimersByTimeAsync(0);
		expect(store.searchFailed).toBe(true);
		expect(store.found).toBeNull();
	});
});

describe('MemberStore actions', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
		vi.clearAllMocks();
	});

	it('preserves draft contract by returning false and setting submitError when starting a chat fails', async () => {
		mocks.startChat.mockResolvedValueOnce({ kind: 'offline' });
		const store = new MemberStore(baseData);
		const ok = await store.startNewChat('Rekap penjualan minggu ini');
		expect(ok).toBe(false);
		expect(store.streaming).toBe(false);
		expect(store.submitError?.kind).toBe('offline');
	});

	it('switches workspace, invalidates both shell and projects, and reports plain error on failure', async () => {
		const fetchMock = vi.fn().mockResolvedValueOnce(new Response(null, { status: 204 }));
		vi.stubGlobal('fetch', fetchMock);
		const store = new MemberStore(baseData);

		const switched = await store.switchWorkspace('org-2');
		expect(switched).toBe(true);
		expect(store.activeWorkspaceId).toBe('org-2');
		expect(store.activeWorkspace).toBe('Warung Kopi Team');
		expect(mocks.invalidate).toHaveBeenCalledWith('app:shell');
		expect(mocks.invalidate).toHaveBeenCalledWith('app:projects');

		fetchMock.mockResolvedValueOnce(new Response(null, { status: 500 }));
		const failed = await store.switchWorkspace('org-1');
		expect(failed).toBe(false);
		expect(store.workspaceError).toBeTruthy();
		expect(store.workspaceError).not.toMatch(/\b500\b/);
	});

	it('remixes a showcase app and redirects to the new workspace', async () => {
		vi.stubGlobal('fetch', vi.fn().mockResolvedValueOnce(new Response('{"type":"redirect","location":"/projects/p-new"}')));
		mocks.deserialize.mockReturnValueOnce({ type: 'redirect', status: 303, location: '/projects/p-new' });
		const store = new MemberStore(baseData);

		const ok = await store.remixShowcase('show-1');
		expect(ok).toBe(true);
		expect(store.remixingId).toBeNull();
		expect(mocks.goto).toHaveBeenCalledWith('/projects/p-new');
	});

	describe('starting an app', () => {
		const ASKED = 'Bikinkan aplikasi kasir untuk Kopi Teduh';

		it('the first message is on screen before the server has answered', async () => {
			let answer!: (response: Response) => void;
			vi.stubGlobal('fetch', vi.fn(() => new Promise<Response>((resolve) => (answer = resolve))));
			mocks.deserialize.mockReturnValueOnce({ type: 'redirect', status: 303, location: '/projects/p-new' });
			mocks.goto.mockImplementationOnce(async () => expect(opening.text, 'until the project is there').toBe(ASKED));
			const started = new MemberStore(baseData).startNewApp('web', ASKED);
			expect(opening.text).toBe(ASKED);
			answer(new Response(''));
			expect(await started).toBe(true);
			expect(mocks.goto).toHaveBeenCalledWith('/projects/p-new');
			expect(opening.text).toBeNull();
		});

		it('a refused start gives the text back in the box', async () => {
			vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('')));
			mocks.deserialize.mockReturnValueOnce({ type: 'failure', status: 409 });
			const store = new MemberStore(baseData);
			expect(await store.startNewApp('web', ASKED)).toBe(false);
			expect([opening.text, store.submitError?.kind]).toEqual([null, 'error']);
		});

		it('an answer that cannot be read lets go of the opening screen and says so', async () => {
			vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('<!doctype html><title>524</title>', { status: 524 })));
			mocks.deserialize.mockImplementationOnce((text: string) => JSON.parse(text));
			const store = new MemberStore(baseData);
			expect(await store.startNewApp('web', ASKED)).toBe(false);
			expect([opening.text, store.streaming, store.submitError?.kind]).toEqual([null, false, 'error']);
		});

		it('a connection that drops halfway lets go of the opening screen too', async () => {
			const broken = new Response(new ReadableStream({ pull: (stream) => stream.error(new TypeError('network error')) }));
			vi.stubGlobal('fetch', vi.fn().mockResolvedValue(broken));
			const store = new MemberStore(baseData);
			expect(await store.startNewApp('web', ASKED)).toBe(false);
			expect([opening.text, store.submitError?.kind]).toEqual([null, 'error']);
		});

		it('sends the mode along only when it is Plan', async () => {
			const sent: (FormDataEntryValue | null)[] = [];
			vi.stubGlobal('fetch', vi.fn(async (_url: string, init: { body: FormData }) => (sent.push(init.body.get('mode')), new Response(''))));
			mocks.deserialize.mockReturnValue({ type: 'failure', status: 400 });
			const store = new MemberStore(baseData);
			await store.startNewApp('web', ASKED);
			await store.startNewApp('web', ASKED, 'plan');
			expect(sent).toEqual([null, 'plan']);
		});
	});
});
