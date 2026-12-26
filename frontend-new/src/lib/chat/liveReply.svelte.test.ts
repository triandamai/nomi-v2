import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import ChatView from './ChatView.svelte';
import type { ChatPageData } from '$lib/server/chatPage';
import type { Shell } from '$lib/server/shell';

const TURN = 'turn-1';
let sockets: FakeSocket[] = [];
let host: HTMLElement;
let answers: Record<string, () => Promise<Response>> = {};
let status: unknown = null;

class FakeSocket extends EventTarget {
	static OPEN = 1;
	readyState = 1;
	constructor(readonly url: string) {
		super();
		sockets.push(this);
		queueMicrotask(() => this.dispatchEvent(new Event('open')));
	}
	send() {}
	close() {}
	say(event: unknown) {
		this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(event) }));
	}
}

const reply = (id: string, content: string, agent = 'Koda') => ({
	id,
	sender: 'assistant',
	content,
	content_html: `<p>${content}</p>`,
	content_blocks: null,
	created_at: '2026-12-24T10:00:10Z',
	my_feedback: null,
	agent_display_name: agent,
	memory_count: 0,
});
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const delta = (event: unknown, session = 'koda', turn = TURN) => ({ kind: 'Delta', turn_job_id: turn, agent_session_id: session, event });
const text = (words: string, session?: string, turn?: string) => delta({ TextDelta: { index: 0, text: words } }, session, turn);

async function openChat() {
	const data = {
		title: 'Kasir Warung Kopi',
		meta: 'Kasir Warung Kopi',
		theme: 'light',
		chat: { id: 'chat-1', title: 'Kasir Warung Kopi', meta: '', pinned: false, inProjectId: 'proj-1', chatType: null, parentSessionId: null, parentTitle: null, externalRefId: null, subSessionCount: 0 },
		subSessions: [],
		messages: [{ ...reply('u1', 'Bikin web kasir buat warung kopi aku'), sender: 'user', agent_display_name: null, created_at: '2026-12-24T10:00:00Z' }],
		hasOlder: false,
		projects: [],
		thinking: 'medium',
		models: { groups: [], selected: null },
		model: null,
		agentStatus: null,
		genUiEnabled: false,
		fromSupport: false,
		crew: { rows: [] },
		usage: null,
	} as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>;
	await render(ChatView, { target: host, props: { data, pane: true } });
	await vi.waitFor(() => expect(sockets.length).toBeGreaterThan(0));
	const socket = sockets.at(-1)!;
	socket.say({ kind: 'AgentSessionStarted', agent_session_id: 'koda', agent_type: 'coding', agent_display_name: 'Koda' });
	return socket;
}

const count = (words: string) => (host.textContent ?? '').split(words).length - 1;

beforeEach(async () => {
	await page.viewport(1280, 800);
	sockets = [];
	answers = {};
	status = null;
	host = document.createElement('div');
	host.style.cssText = 'width:480px;height:760px;display:flex;flex-direction:column';
	document.body.append(host);
	vi.stubGlobal('WebSocket', FakeSocket);
	vi.stubGlobal('fetch', async (input: RequestInfo | URL) => {
		const id = String(input).match(/messages\/([^/?]+)/)?.[1];
		if (String(input).includes('/agent-status')) return json(status);
		return id && answers[id] ? answers[id]() : json({});
	});
});

afterEach(() => {
	vi.unstubAllGlobals();
	host.remove();
});

describe('a reply while it is written', () => {
	it('stays on screen until the saved copy takes its place, once', async () => {
		let load: (response: Response) => void = () => {};
		answers.m1 = () => new Promise((resolve) => (load = resolve));
		const socket = await openChat();
		socket.say(text('Menu dan keranjang sudah jadi.'));
		await vi.waitFor(() => expect(count('Menu dan keranjang sudah jadi.')).toBe(1), { timeout: 5000 });
		const seen: number[] = [];
		const watcher = new MutationObserver(() => seen.push(count('Menu dan keranjang sudah jadi.')));
		watcher.observe(host, { childList: true, subtree: true, characterData: true });

		socket.say(delta({ Done: {} }));
		socket.say({ kind: 'MessageCreated', message_id: 'm1' });
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: 'waiting', detail: null });
		socket.say({ kind: 'TurnCompleted', turn_job_id: TURN, message_id: 'm1' });
		await new Promise((resolve) => setTimeout(resolve, 150));
		expect(count('Menu dan keranjang sudah jadi.')).toBe(1);

		load(json(reply('m1', 'Menu dan keranjang sudah jadi.')));
		await vi.waitFor(() => expect(host.querySelector('.cv-v4-stream-text')).toBeNull());
		await new Promise((resolve) => setTimeout(resolve, 50));
		watcher.disconnect();
		expect(new Set(seen)).toEqual(new Set([1]));
	});

	it('offers to load it again when the saved copy can’t be reached', async () => {
		let tries = 0;
		answers.m1 = async () => (++tries <= 6 ? json({ error: 'busy' }, 503) : json(reply('m1', 'Laporan harian siap.')));
		const socket = await openChat();
		socket.say(text('Laporan harian siap.'));
		socket.say(delta({ Done: {} }));
		socket.say({ kind: 'MessageCreated', message_id: 'm1' });
		socket.say({ kind: 'TurnCompleted', turn_job_id: TURN, message_id: 'm1' });
		const again = page.getByRole('button', { name: /reload|muat ulang/i });
		await expect.element(again, { timeout: 6000 }).toBeVisible();
		expect(count('Laporan harian siap.')).toBe(1);
		await again.click();
		await vi.waitFor(() => expect(host.querySelector('.cv-v4-stream-text')).toBeNull());
		expect(count('Laporan harian siap.')).toBe(1);
		expect(again.query()).toBeNull();
	});

	it('shows two agents’ words apart', async () => {
		const socket = await openChat();
		socket.say(text('Koda satu, '));
		socket.say({ kind: 'AgentSessionStarted', agent_session_id: 'sora', agent_type: 'design', agent_display_name: 'Sora' });
		socket.say(text('Sora satu, ', 'sora', 'turn-2'));
		socket.say(text('Koda dua.'));
		socket.say(text('Sora dua.', 'sora', 'turn-2'));
		await vi.waitFor(() => expect(count('Koda satu, Koda dua.')).toBe(1));
		expect(count('Sora satu, Sora dua.')).toBe(1);
	});

	it('doesn’t move when the saved copy takes its place', async () => {
		answers.m0 = async () => json({ ...reply('m0', '🧠 Cek dulu halaman menu dan keranjang.'), content_blocks: [{ kind: 'reasoning', text: 'Cek dulu halaman menu dan keranjang.' }], created_at: '2026-12-24T10:00:09Z' });
		answers.m1 = async () => json(reply('m1', 'Halaman kasir sudah bisa dicoba.'));
		const socket = await openChat();
		socket.say(delta({ ThinkingDelta: { index: 0, text: 'Cek dulu halaman menu dan keranjang.' } }));
		socket.say(text('Halaman kasir sudah bisa dicoba.'));
		await vi.waitFor(() => expect(host.querySelector('.cv-v4-stream-text')).not.toBeNull());
		await new Promise((resolve) => setTimeout(resolve, 100));
		const topOf = (selector: string) => host.querySelector(selector)!.getBoundingClientRect().top;
		const before = topOf('.cv-v4-stream-text');
		socket.say(delta({ Done: {} }));
		socket.say({ kind: 'MessageCreated', message_id: 'm0' });
		await new Promise((resolve) => setTimeout(resolve, 60));
		expect(topOf('.cv-v4-stream-text')).toBe(before);
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: 'waiting', detail: null });
		socket.say({ kind: 'TurnCompleted', turn_job_id: TURN, message_id: 'm1' });
		await vi.waitFor(() => expect(host.querySelector('.cv-v4-stream-text')).toBeNull());
		await new Promise((resolve) => setTimeout(resolve, 100));
		const walker = document.createTreeWalker(host, NodeFilter.SHOW_TEXT);
		let saved: HTMLElement | null = null;
		while (walker.nextNode()) if (walker.currentNode.textContent?.includes('Halaman kasir sudah bisa dicoba.')) saved = walker.currentNode.parentElement;
		expect(Math.abs(saved!.getBoundingClientRect().top - before)).toBeLessThanOrEqual(1);
	});

	const scroller = () => host.querySelector<HTMLElement>('.overflow-y-auto')!;
	const lines = (from: number, to: number) => Array.from({ length: to - from }, (_, i) => `Baris ${from + i} dari laporan harian warung kopi.`).join('\n') + '\n';
	const written = (line: number) => vi.waitFor(() => expect(count(`Baris ${line} dari laporan harian warung kopi.`)).toBe(1), { timeout: 5000 });
	const settle = () => new Promise((resolve) => setTimeout(resolve, 60));

	it('follows the words while the person is at the end', async () => {
		const socket = await openChat();
		socket.say(text(lines(0, 60)));
		await written(59);
		await settle();
		socket.say(text(lines(60, 90)));
		await written(89);
		await settle();
		const box = scroller();
		expect(box.scrollHeight - box.scrollTop - box.clientHeight).toBeLessThan(4);
	});

	it('leaves the person where they are once they scroll up, even a little', async () => {
		const socket = await openChat();
		socket.say(text(lines(0, 60)));
		await written(59);
		await settle();
		const box = scroller();
		box.scrollTop -= 40;
		await new Promise((resolve) => setTimeout(resolve, 60));
		const at = box.scrollTop;
		socket.say(text(lines(60, 90)));
		await written(89);
		await settle();
		expect(Math.abs(box.scrollTop - at)).toBeLessThan(2);
	});

	it('says which page Koda is writing and how far they are', async () => {
		const socket = await openChat();
		socket.say(delta({ ContentBlockStart: { index: 1, block: { ToolUse: { id: 't1', name: 'write_file' } } } }));
		socket.say(delta({ ToolInputDelta: { index: 1, partial_json: '{"path":"src/routes/keranjang/+page.svelte","content":"<h1>\\nKeranjang\\n' } }));
		await expect.element(page.getByRole('button', { name: /Writing Keranjang · 3 lines/ })).toBeVisible();
		expect(host.textContent).not.toContain('+page.svelte');
	});

	it('keeps one Koda block while the pages come in', async () => {
		answers.f1 = async () =>
			json({ ...reply('f1', '📝 Wrote `menu.html`'), content_blocks: [{ kind: 'file_write', path: 'menu.html', content: '<h1>Menu</h1>', previous_content: null }], created_at: '2026-12-24T10:00:09Z' });
		status = { agent_session_id: 'koda', agent_type: 'coding', current_phase: 'thinking', current_phase_detail: null };
		const socket = await openChat();
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', agent_display_name: 'Koda', phase: 'calling_tool', detail: 'write_file', subject: 'menu.html' });
		socket.say({ kind: 'MessageCreated', message_id: 'f1' });
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', agent_display_name: 'Koda', phase: 'calling_tool', detail: 'write_file', subject: 'keranjang.html' });
		await new Promise((resolve) => setTimeout(resolve, 200));
		expect(host.querySelectorAll('article[aria-label="Koda"]').length).toBe(1);
		await expect.element(page.getByText(/2 (steps|langkah)/)).toBeVisible();
	});

	it('says one calm line when the connection drops, then goes on where Koda is', async () => {
		const socket = await openChat();
		socket.say(text('Menu dulu, '));
		await vi.waitFor(() => expect(count('Menu dulu,')).toBe(1));
		socket.dispatchEvent(new CloseEvent('close', { code: 1006 }));
		status = { agent_session_id: 'koda', agent_type: 'coding', current_phase: 'thinking', current_phase_detail: null };
		await vi.waitFor(() => expect(sockets.length).toBeGreaterThan(1), { timeout: 4000 });
		await new Promise((resolve) => setTimeout(resolve, 100));
		expect(count('Menu dulu,')).toBe(1);
		await expect.element(page.getByRole('button', { name: /stop/i }).first()).toBeVisible();
	});

	it('on a phone, says the crew works only while they do', async () => {
		await page.viewport(390, 844);
		const banner = () => host.querySelector('.cv-v4-m-work-label');
		status = { agent_session_id: 'koda', agent_type: 'coding', current_phase: 'waiting', current_phase_detail: null };
		const socket = await openChat();
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', agent_display_name: 'Koda', phase: 'waiting', detail: null });
		await new Promise((resolve) => setTimeout(resolve, 200));
		expect(banner()).toBeNull();
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', agent_display_name: 'Koda', phase: 'thinking', detail: null });
		await vi.waitFor(() => expect(banner()).not.toBeNull());
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', agent_display_name: 'Koda', phase: 'waiting', detail: null });
		await vi.waitFor(() => expect(banner()).toBeNull());
	});

	it('says so when the model takes long, until the first word', async () => {
		const socket = await openChat();
		socket.say({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: 'slow', detail: null });
		await expect.element(page.getByText('Taking longer than usual, still on it')).toBeVisible();
		socket.say(text('Menu'));
		await vi.waitFor(() => expect(count('Taking longer')).toBe(0));
	});
});
