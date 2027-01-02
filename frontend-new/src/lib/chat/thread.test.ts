import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { handEditLine } from './handEdit';
import { repeatsCard, threadEntries, turnDuration, withLiveWork } from './thread';

let clock = 0;
function msg(partial: Partial<RenderedMessage> & { at?: string }): RenderedMessage {
	clock += 1;
	const { at, ...rest } = partial;
	return {
		id: `m${clock}`,
		sender: 'assistant',
		content: '',
		content_html: '',
		content_blocks: null,
		created_at: at ?? new Date(Date.UTC(2026, 9, 21, 7, 0, clock)).toISOString(),
		my_feedback: null,
		agent_display_name: 'Nomi',
		memory_count: 0,
		...rest,
	};
}

const options = { locale: 'en', now: new Date('2026-10-21T08:00:00Z'), timeZone: 'UTC', newFromId: null };

describe('threadEntries', () => {
	it('opens each day with its divider and folds thinking into the reply', () => {
		const ask = msg({ sender: 'user', content: 'Plan Bandung', at: '2026-10-20T10:00:00Z', agent_display_name: null });
		const old = msg({ content: 'Five steps.', at: '2026-10-20T10:00:09Z' });
		const user = msg({ sender: 'user', content: 'And food?', at: '2026-10-21T07:00:00Z', agent_display_name: null });
		const thinking = msg({ content: '🧠 x', content_blocks: [{ kind: 'reasoning', text: 'Looking at October.' }], at: '2026-10-21T07:00:02Z' });
		const reply = msg({ content: 'Rp 2,1 jt.', at: '2026-10-21T07:00:09Z' });
		const entries = threadEntries([ask, old, user, thinking, reply], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply', 'day', 'user', 'reply']);
		expect(entries[0]).toMatchObject({ label: 'Yesterday' });
		expect(entries[3]).toMatchObject({ label: 'Today' });
		expect(entries[5]).toMatchObject({ message: reply, reasoning: ['Looking at October.'], latest: true, turnStart: user.created_at });
		expect(entries[2]).toMatchObject({ latest: false });
		expect(entries[4]).toMatchObject({ latest: true });
		expect(entries[1]).toMatchObject({ latest: false });
	});

	it('marks where the person left off', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const a = msg({ content: 'a' });
		const b = msg({ content: 'b' });
		const entries = threadEntries([user, a, b], { ...options, newFromId: a.id });
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'new', 'reply', 'reply']);
		expect(entries[2]).toEqual({ type: 'new', count: 2 });
	});

	it('says what a person changed by hand on a line of its own, without starting a new turn', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const reply = msg({ content: 'Done.' });
		const changed = msg({ content: 'Rani changed 3 things on /menu', content_blocks: [{ kind: 'hand_edit', user_id: 'u1', name: 'Rani', page: '/menu', count: 3, version: 13, before: 12 }] as RenderedMessage['content_blocks'] });
		const entries = threadEntries([user, reply, changed], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply', 'edit']);
		expect(entries[1]).toMatchObject({ latest: true });
		expect(entries[3]).toMatchObject({ edit: { by: 'u1', name: 'Rani', page: '/menu', count: 3, version: 13, before: 12 } });
		expect(handEditLine({ by: 'u1', name: 'Rani', page: '/menu', count: 3, version: 13, before: 12 }, 'u1')).toBe('You changed 3 things on /menu');
		expect(handEditLine({ by: 'u1', name: 'Rani', page: '/', count: 1, version: 13, before: 12 }, 'u2')).toBe('Rani changed 1 thing on the home page');
	});

	it('says where someone took the app back to on a line of its own', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const back = msg({ content: 'Rani took the app back to version 10', content_blocks: [{ kind: 'went_back', user_id: 'u1', name: 'Rani', version: 13, restored_from: 10, before: 12 }] as RenderedMessage['content_blocks'] });
		const entries = threadEntries([user, msg({ content: 'Done.' }), back], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply', 'went_back']);
		expect(entries[1]).toMatchObject({ latest: true });
		expect(entries[3]).toMatchObject({ went: { by: 'u1', name: 'Rani', version: 13, restoredFrom: 10, before: 12 } });
	});

	it('reads an error bubble as a failure, and a quota card too', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const failed = msg({ content: 'DeepSeek is having trouble right now. Try again in a moment.', content_blocks: [{ kind: 'run_failed', retry: { target: 'last_message' } }] });
		const entries = threadEntries([user, failed], options);
		expect(entries.at(-1)).toMatchObject({ type: 'reply', failure: { kind: 'provider_down', retry: true } });
	});

	it('collapses consecutive error bubbles into one card so one turn never bombs the chat', () => {
		const user = msg({ sender: 'user', agent_display_name: null, content: 'Lanjutkan dari bagian terakhir' });
		const err1 = msg({ content: 'Something went wrong talking to the AI provider. Send your message again.', content_blocks: [{ kind: 'run_failed', retry: { target: 'turn', turn_job_id: 't1' } }] });
		const err2 = msg({ content: 'Something went wrong talking to the AI provider. Send your message again.', content_blocks: [{ kind: 'run_failed', retry: { target: 'turn', turn_job_id: 't2' } }] });
		const err3 = msg({ content: 'Something went wrong talking to the AI provider. Send your message again.', content_blocks: [{ kind: 'run_failed', retry: { target: 'turn', turn_job_id: 't3' } }] });
		const entries = threadEntries([user, err1, err2, err3], options);
		const failures = entries.filter((entry) => entry.type === 'reply' && entry.failure);
		expect(failures).toHaveLength(1);
		expect(failures[0]).toMatchObject({ type: 'reply', key: err3.id, message: { id: err3.id } });
	});

	it('turns a follow-ups card into follow-ups for the reply before it, while they still apply', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const reply = msg({ content: 'Done.' });
		const next = msg({ content: '', content_blocks: [{ kind: 'suggestions', items: ['Compare with September'] }] });
		const latest = threadEntries([user, reply, next], options);
		expect(latest.map((entry) => entry.type)).toEqual(['day', 'user', 'reply']);
		expect(latest.at(-1)).toMatchObject({ followUps: ['Compare with September'] });
		const later = threadEntries([user, reply, next, msg({ sender: 'user', agent_display_name: null })], options);
		expect(later.filter((entry) => entry.type === 'reply')[0]).toMatchObject({ followUps: [] });
	});
});

describe('turnDuration', () => {
	it('is how long the reply took after the person asked, in seconds', () => {
		expect(turnDuration('2026-10-21T07:00:00Z', '2026-10-21T07:00:09.400Z')).toBe('9s');
		expect(turnDuration('2026-10-21T07:00:00Z', '2026-10-21T07:02:05Z')).toBe('2m 5s');
		expect(turnDuration(null, '2026-10-21T07:02:05Z')).toBeUndefined();
		expect(turnDuration('2026-10-21T07:00:00Z', '2026-10-21T07:00:00.100Z')).toBe('0s');
	});
});

describe('action cards', () => {
	const decision = {
		kind: 'view',
		view: 'decision',
		question: 'Which direction should we take?',
		options: [
			{ label: 'Lean Operator', detail: 'Clean fintech', recommended: true },
			{ label: 'Studio Craft', detail: 'Warm editorial' },
			{ label: 'Dark Velocity', detail: 'High-contrast dark' },
		],
	};
	const card = (content: string) => msg({ agent_display_name: 'Sora', content, content_blocks: [decision] });

	it('draws a card under the text the same crew member says after it', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const thinking = msg({ agent_display_name: 'Sora', content: '', content_blocks: [{ kind: 'reasoning', text: 'Three looks.' }] });
		const shown = card('');
		const reply = msg({ agent_display_name: 'Sora', content: 'Here are three looks for FlowBudget; I would take the first.' });
		const entries = threadEntries([user, thinking, shown, reply], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply']);
		expect(entries[2]).toMatchObject({ message: reply, cards: [shown], quiet: false, reasoning: ['Three looks.'] });
	});

	it('drops text that only repeats the options on the card', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const shown = card('Directions saved as version 1: Lean Operator (lean-operator), Studio Craft (studio-craft), Dark Velocity (dark-velocity).');
		const reply = msg({ agent_display_name: 'Sora', content: '- **Lean Operator** (Recommended)\n- **Studio  craft**: warm\n- **Dark Velocity**: dark\n\nWhich one?' });
		const entries = threadEntries([user, shown, reply], options);
		expect(entries[2]).toMatchObject({ message: reply, cards: [shown], quiet: true });
	});

	it('keeps a card in place when no text follows it in the turn', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const shown = card('');
		const other = msg({ agent_display_name: 'Nomi', content: 'Sora is on it.' });
		const next = msg({ sender: 'user', agent_display_name: null });
		const late = msg({ agent_display_name: 'Sora', content: 'Later.' });
		const entries = threadEntries([user, shown, other, next, late], options);
		expect(entries.filter((entry) => entry.type === 'reply').map((entry) => entry.type === 'reply' && entry.message.id)).toEqual([shown.id, other.id, late.id]);
		expect(entries[2]).toMatchObject({ message: shown, quiet: false, cards: [] });
	});

	it('only calls text a repeat when it names every option', () => {
		expect(repeatsCard('Lean Operator and Studio Craft', [card('')])).toBe(false);
		expect(repeatsCard('lean operator, studio craft or dark velocity?', [card('')])).toBe(true);
		expect(repeatsCard('Approve it?', [msg({ content_blocks: [{ kind: 'approval_request', id: 'a', status: 'pending' }] })])).toBe(false);
	});
});

describe('images Sora made', () => {
	const image = (file: string) => msg({ agent_display_name: 'Sora', content: 'An image (4:5)', content_blocks: [{ kind: 'image', url: `/design-images/c1/${file}`, aspect: '4:5', size: '1K', model: 'gemini', usd: 0.03 }] });

	it('sit under what Sora says after them, as one turn of pictures', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const [a, b] = [image('a.jpg'), image('b.jpg')];
		const reply = msg({ agent_display_name: 'Sora', content: 'Here are two for the menu.' });
		const entries = threadEntries([user, a, b, reply], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply']);
		expect(entries[2]).toMatchObject({ message: reply, cards: [a, b], quiet: false });
	});

	it('show alone, without their plain line, when nothing follows them', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const a = image('a.jpg');
		const entries = threadEntries([user, a], options);
		expect(entries[2]).toMatchObject({ message: a, cards: [], quiet: true });
	});

	it('made one after another, stay one set while Sora is still working', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const [a, b] = [image('a.jpg'), image('b.jpg')];
		const entries = threadEntries([user, a, b], options);
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply']);
		expect(entries[2]).toMatchObject({ message: b, cards: [a], quiet: true });
	});
});

describe('a to-do list reply', () => {
	it('draws only the card, not its fallback text (issue #335)', () => {
		const todo = msg({ agent_display_name: 'Koda', content: '📋 To-do list:\n[~] Configure package.json\n[ ] Set up Relay schema\n', content_blocks: [{ kind: 'todo_list', items: [{ id: '1', text: 'Configure package.json', status: 'in_progress' }] }] as never });
		const entries = threadEntries([msg({ sender: 'user', content: 'Build it' }), todo], options);
		const reply = entries.find((entry) => entry.type === 'reply');
		expect(reply?.type === 'reply' && reply.quiet).toBe(true);
	});
});

describe('a card that carries its own text for older apps', () => {
	const quiet = (block: Record<string, unknown>, content: string) => {
		const entries = threadEntries([msg({ sender: 'user', content: 'Buat kasir' }), msg({ agent_display_name: 'Koda', content, content_blocks: [block] as never })], options);
		const reply = entries.find((entry) => entry.type === 'reply');
		return reply?.type === 'reply' && reply.quiet;
	};
	const question = { question: 'Bayar pakai apa?', options: [{ label: 'Tunai + QRIS' }, { label: 'Tunai saja' }] };

	it('draws only the card, for a question that doesn’t stop the work and for a plan in parts', () => {
		expect(quiet({ kind: 'questions', blocking: false, questions: [question] }, 'Bayar pakai apa? Tunai saja')).toBe(true);
		expect(quiet({ kind: 'plan', title: 'Kasir', parts: { purpose: 'Mencatat pesanan' } }, '# Kasir')).toBe(true);
	});

	it('keeps what was said around a question that stops the work, and around an old plan', () => {
		expect(quiet({ kind: 'questions', questions: [question] }, 'Sebelum mulai, satu hal')).toBe(false);
		expect(quiet({ kind: 'plan', title: 'Kasir', parts: null }, 'Ini rencananya')).toBe(false);
	});
});

describe('withLiveWork', () => {
	const wrote = (path: string) => msg({ content: `Wrote ${path}`, content_blocks: [{ kind: 'file_write', path, content: 'a\nb', previous_content: null }], agent_display_name: 'Koda' });

	it('hands the saved steps of who is working to their live reply', () => {
		const user = msg({ sender: 'user', agent_display_name: null });
		const entries = threadEntries([user, wrote('menu.html'), wrote('keranjang.html')], options);
		const { shown, saved } = withLiveWork(entries, ['Koda']);
		expect(shown.map((entry) => entry.type)).toEqual(['day', 'user']);
		expect(saved.Koda.activities.map((step) => step.target)).toEqual(['menu.html', 'keranjang.html']);
	});

	it('leaves everyone else’s steps, and an earlier turn’s, where they are', () => {
		const first = msg({ sender: 'user', agent_display_name: null });
		const old = wrote('menu.html');
		const second = msg({ sender: 'user', agent_display_name: null });
		expect(withLiveWork(threadEntries([first, old, second], options), ['Koda']).shown).toHaveLength(4);
		expect(withLiveWork(threadEntries([first, old], options), ['Sora']).shown).toHaveLength(3);
	});
});

describe('a publish in the thread', () => {
	const noted = (ok: boolean, at: string, environment = 'production') =>
		msg({ content: ok ? 'Published to production' : 'Publishing to production failed', at, agent_display_name: null, content_blocks: [{ kind: 'project_event', event: 'deploy', ok, environment, text: '' }] as unknown as RenderedMessage['content_blocks'] });
	const user = (at: string) => msg({ sender: 'user', agent_display_name: null, at });
	const failed = { id: 'p1', at: '2026-10-21T07:10:00Z', outcome: 'failed' as const, alone: true };

	it('draws a failed publish once, where its message is, with what came later below it', () => {
		const note = noted(false, '2026-10-21T07:10:01Z');
		const later = msg({ content: 'Fixed.', at: '2026-10-21T07:21:00Z' });
		const entries = threadEntries([user('2026-10-21T07:00:00Z'), note, user('2026-10-21T07:20:00Z'), later], { ...options, moments: [failed] });
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'moment', 'user', 'reply']);
		expect(entries[2]).toMatchObject({ moment: failed, message: note });
	});

	it('puts a publish the chat has no message for where it happened', () => {
		const entries = threadEntries([user('2026-10-21T07:00:00Z'), user('2026-10-21T07:20:00Z')], { ...options, moments: [failed] });
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'moment', 'user']);
		expect(threadEntries([], { ...options, moments: [failed] }).map((entry) => entry.type)).toEqual(['day', 'moment']);
	});

	it('leaves out an old failure the chat said nothing about', () => {
		expect(threadEntries([user('2026-10-21T07:20:00Z')], { ...options, moments: [{ ...failed, alone: false }] }).map((entry) => entry.type)).toEqual(['day', 'user']);
	});

	it('gives each failure its own message and leaves the ones about another place as they read', () => {
		const first = noted(false, '2026-10-21T07:10:01Z');
		const second = noted(false, '2026-10-21T07:12:01Z');
		const dev = noted(false, '2026-10-21T07:12:30Z', 'dev');
		const again = { id: 'p2', at: '2026-10-21T07:12:00Z', outcome: 'failed' as const, alone: true };
		const entries = threadEntries([first, second, dev], { ...options, moments: [again, failed] });
		expect(entries.slice(1)).toMatchObject([
			{ type: 'moment', moment: { id: 'p1' }, message: first },
			{ type: 'moment', moment: { id: 'p2' }, message: second },
			{ type: 'reply', message: dev },
		]);
	});

	it('keeps the message that says the app is live and puts its card after it', () => {
		const note = noted(true, '2026-10-21T07:10:01Z');
		const entries = threadEntries([note, user('2026-10-21T07:20:00Z')], { ...options, moments: [{ id: 'p3', at: '2026-10-21T07:10:00Z', outcome: 'live', alone: true }] });
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'reply', 'moment', 'user']);
	});

	it('keeps the offer to fix it off the reply before, since the card has the button', () => {
		const offer = msg({ agent_display_name: 'Nomi', at: '2026-10-21T07:10:02Z', content_blocks: [{ kind: 'suggestions', items: ['Fix it'] }] as RenderedMessage['content_blocks'] });
		const entries = threadEntries([user('2026-10-21T07:00:00Z'), msg({ content: 'Done.', at: '2026-10-21T07:01:00Z' }), noted(false, '2026-10-21T07:10:01Z'), offer], { ...options, moments: [failed] });
		expect(entries.map((entry) => entry.type)).toEqual(['day', 'user', 'reply', 'moment']);
		expect(entries[2]).toMatchObject({ followUps: [] });
	});

	it('leaves the failed message as it reads when the publish is unknown', () => {
		expect(threadEntries([noted(false, '2026-10-21T07:10:01Z')], options).map((entry) => entry.type)).toEqual(['day', 'reply']);
	});
});
