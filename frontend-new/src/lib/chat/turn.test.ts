import { describe, expect, it } from 'vitest';
import { applyChatEvent, idleTurn, isWorking, mainStream, messageLanded, otherStreams, retryInfo, turnCaughtUp, turnResumed, turnSent, turnStopped, turnTrouble, turnWithAgentActivity, type LiveTurn } from './turn';
import type { ChatEvent } from './events';

const T = 'turn-1';
const delta = (event: unknown, turn = T): ChatEvent => ({ kind: 'Delta', turn_job_id: turn, event });
const play = (events: [ChatEvent, number][], from: LiveTurn = turnSent(idleTurn(), 0)) => events.reduce((state, [event, at]) => applyChatEvent(state, event, at), from);

const written = (turn: LiveTurn) => mainStream(turn)?.reply.text ?? '';
const saved = (id: string, content: string, agent: string | null = null) => ({ id, sender: 'assistant' as const, content, agent_display_name: agent });

describe('the live turn', () => {
	it('works from the send until the turn completes, and times itself', () => {
		const sent = turnSent(idleTurn(), 1000);
		expect(isWorking(sent)).toBe(true);
		expect(sent.startedAt).toBe(1000);
		const streaming = play([[delta({ TextDelta: { index: 0, text: 'Food is ' } }), 1500]], sent);
		expect(streaming.openTurns).toEqual([T]);
		expect(written(streaming)).toBe('Food is ');
		const done = play([[{ kind: 'TurnCompleted', turn_job_id: T, message_id: 'm1' }, 2000]], streaming);
		expect(isWorking(done)).toBe(false);
		expect(written(messageLanded(done, saved('m1', 'Food is ')))).toBe('');
	});

	it('streams the thinking, then says how long it took once the text starts', () => {
		const state = play([
			[delta({ ContentBlockStart: { index: 0, block: 'Thinking' } }), 1000],
			[delta({ ThinkingDelta: { index: 0, text: 'Looking at October.' } }), 1000],
			[delta({ ThinkingDelta: { index: 0, text: ' Food is up.' } }), 4000],
			[delta({ TextDelta: { index: 1, text: 'Food' } }), 9000],
		]);
		expect(mainStream(state)?.reply.thinking).toBe('Looking at October. Food is up.');
		expect(mainStream(state)?.thoughtFor).toBe(3000);
	});

	it('knows who is answering and what they are doing', () => {
		const state = play([
			[{ kind: 'AgentSessionStarted', agent_session_id: 'a', agent_type: 'money', agent_display_name: 'Dana' }, 10],
			[{ kind: 'AgentPhaseChanged', agent_session_id: 'a', phase: 'calling_tool', detail: 'dana.records', subject: 'October', agent_display_name: 'Dana' }, 20],
		]);
		expect(state.agent).toBe('Dana');
		expect(state.phase).toEqual({ phase: 'calling_tool', detail: 'dana.records', subject: 'October' });
		const waiting = applyChatEvent(state, { kind: 'AgentPhaseChanged', agent_session_id: 'a', phase: 'waiting', detail: null }, 30);
		expect(waiting.phase).toBeNull();
	});

	it('keeps what was written when the stream is cut off, with the reason the server gave', () => {
		const state = play([
			[delta({ TextDelta: { index: 0, text: 'Most of the difference is' } }), 1000],
			[{ kind: 'TurnFailed', turn_job_id: T, error: 'DeepSeek is having trouble right now. Try again in a moment.' }, 19000],
		]);
		expect(isWorking(state)).toBe(false);
		expect(written(state)).toBe('Most of the difference is');
		expect(state.end).toEqual({ status: 'interrupted', elapsedMs: 19000, reason: 'DeepSeek is having trouble right now. Try again in a moment.' });
	});

	it('lets the failure notice speak when nothing was written yet', () => {
		const state = play([[{ kind: 'TurnFailed', turn_job_id: T, error: 'Something went wrong talking to the AI provider.' }, 500]]);
		expect(state.end).toBeNull();
		expect(written(state)).toBe('');
		expect(isWorking(state)).toBe(false);
	});

	it('hands over to the real message once it lands', () => {
		const state = play([
			[delta({ TextDelta: { index: 0, text: 'Hi' } }), 10],
			[delta({ Done: {} }), 15],
			[{ kind: 'MessageCreated', message_id: 'm2' }, 20],
		]);
		expect(written(state)).toBe('Hi');
		expect(written(messageLanded(state, saved('m2', 'Hi')))).toBe('');
	});

	it('stops: what was written stays, marked stopped, and late deltas are ignored', () => {
		const streaming = play([[delta({ TextDelta: { index: 0, text: 'Food is' } }), 1000]]);
		const stopped = turnStopped(streaming, 3000);
		expect(isWorking(stopped)).toBe(false);
		expect(stopped.end).toEqual({ status: 'stopped', elapsedMs: 3000, reason: '' });
		const late = play([[delta({ TextDelta: { index: 0, text: ' more' } }), 3100]], stopped);
		expect(written(late)).toBe('Food is');
		expect(isWorking(late)).toBe(false);
	});

	it('a stop with nothing written leaves nothing behind', () => {
		const stopped = turnStopped(turnSent(idleTurn(), 0), 10);
		expect(stopped.end).toBeNull();
		expect(written(stopped)).toBe('');
	});

	it('a new send starts clean', () => {
		const stopped = turnStopped(play([[delta({ TextDelta: { index: 0, text: 'x' } }), 1]]), 2);
		expect(turnSent(stopped, 5)).toMatchObject({ end: null, stopRequested: false, streams: [], startedAt: 5 });
	});

	it('settles when the crew is done with the chat', () => {
		const state = play([[{ kind: 'ChatSettled', outcome: 'done', waiting: null, agent: 'Nomi' }, 10]]);
		expect(isWorking(state)).toBe(false);
	});

	it('follows other turns (a hand-off, a scheduled run) to their own end', () => {
		const state = play(
			[
				[delta({ TextDelta: { index: 0, text: 'a' } }, 'one'), 1],
				[delta({ TextDelta: { index: 0, text: 'b' } }, 'two'), 2],
				[{ kind: 'TurnCompleted', turn_job_id: 'one', message_id: 'm' }, 3],
			],
			idleTurn(),
		);
		expect(state.openTurns).toEqual(['two']);
		expect(isWorking(state)).toBe(true);
	});

	it('restores active agent session activity and settles on waiting', () => {
		const active = turnWithAgentActivity(idleTurn(), { agent_session_id: 'a1', agent_name: 'Koda', phase: 'thinking', detail: null }, 1000);
		expect(isWorking(active)).toBe(true);
		expect(active.agent).toBe('Koda');
		expect(active.openTurns).toEqual(['a1']);
		expect(active.phase).toEqual({ phase: 'thinking', detail: null, subject: null });

		const waiting = turnWithAgentActivity(active, { agent_session_id: 'a1', agent_name: 'Koda', phase: 'waiting', detail: null }, 1500);
		expect(isWorking(waiting)).toBe(false);
		expect(waiting.phase).toBeNull();
		expect(waiting.openTurns).toEqual([]);
	});

	it('tracks agent session lifecycle via events', () => {
		const started = applyChatEvent(idleTurn(), { kind: 'AgentSessionStarted', agent_session_id: 'a2', agent_type: 'coding', agent_display_name: 'Koda' }, 1000);
		expect(isWorking(started)).toBe(true);
		expect(started.openTurns).toEqual(['a2']);
		expect(started.agent).toBe('Koda');

		const ended = applyChatEvent(started, { kind: 'AgentSessionEnded', agent_session_id: 'a2', reason: 'done' }, 2000);
		expect(isWorking(ended)).toBe(false);
		expect(ended.openTurns).toEqual([]);
	});
});

describe('each agent’s stream', () => {
	const started = (id: string, name: string, model?: string): ChatEvent => ({ kind: 'AgentPhaseChanged', agent_session_id: id, phase: 'thinking', detail: null, agent_display_name: name, model });
	const thinking = (text: string, session?: string, turn = T): ChatEvent => ({ kind: 'Delta', turn_job_id: turn, agent_session_id: session, event: { ThinkingDelta: { index: 0, text } } });

	it('keeps two agents thinking at once apart, each with who and on what model', () => {
		const state = play([
			[started('s-nomi', 'Nomi', 'deepseek-flash'), 1000],
			[started('s-sora', 'Sora', 'gemini-2.5-pro'), 2000],
			[thinking('Reading the brief.', 's-nomi'), 3000],
			[thinking('Sketching the cover.', 's-sora'), 4000],
			[thinking(' Then the menu.', 's-nomi'), 5000],
		]);
		expect(state.streams.map((stream) => [stream.agent, stream.model, stream.thinking])).toEqual([
			['Nomi', 'deepseek-flash', 'Reading the brief. Then the menu.'],
			['Sora', 'gemini-2.5-pro', 'Sketching the cover.'],
		]);
		expect(state.streams[1].startedAt).toBe(2000);
	});

	it('keeps counting through the tool steps: a posted message doesn’t empty it', () => {
		const state = play([
			[thinking('Reading October.'), 1000],
			[delta({ Done: {} }), 2000],
			[{ kind: 'MessageCreated', message_id: 'm1' }, 2100],
			[thinking('Now September.'), 3000],
		]);
		expect(mainStream(state)?.reply.thinking).toBe('Now September.');
		expect(state.streams).toHaveLength(1);
		expect(state.streams[0].thinking).toBe('Reading October.\n\nNow September.');
	});

	it('times the thinking from its first word to its last', () => {
		const state = play([
			[thinking('Reading.'), 1000],
			[thinking(' Still reading.'), 21_000],
			[delta({ TextDelta: { index: 1, text: 'Food' } }), 25_000],
		]);
		expect(state.streams[0].thoughtFor).toBe(20_000);
	});

	it('falls back to the turn and the latest agent before the backend names the session', () => {
		const state = play([
			[started('s-dana', 'Dana'), 500],
			[thinking('Checking the records.'), 1000],
		]);
		expect(state.streams).toEqual([expect.objectContaining({ key: T, agent: 'Dana', model: null })]);
	});

	it('names the model once the thinking phase says it, for a stream already going', () => {
		const state = play([
			[thinking('Sketching.', 's-sora'), 1000],
			[started('s-sora', 'Sora', 'gemini-2.5-pro'), 1500],
		]);
		expect(state.streams[0]).toMatchObject({ agent: 'Sora', model: 'gemini-2.5-pro' });
	});

	it('starts clean on the next send once the turn is over', () => {
		const state = play([
			[thinking('Reading.'), 1000],
			[{ kind: 'TurnCompleted', turn_job_id: T, message_id: 'm1' }, 1500],
		]);
		expect(turnSent(state, 2000).streams).toEqual([]);
	});
});

describe('two agents writing at once', () => {
	const text = (words: string, session: string, turn = T): ChatEvent => ({ kind: 'Delta', turn_job_id: turn, agent_session_id: session, event: { TextDelta: { index: 0, text: words } } });
	const over = (session: string, turn = T): ChatEvent => ({ kind: 'Delta', turn_job_id: turn, agent_session_id: session, event: { Done: {} } });
	const started = (id: string, name: string): ChatEvent => ({ kind: 'AgentSessionStarted', agent_session_id: id, agent_type: name.toLowerCase(), agent_display_name: name });
	const both: [ChatEvent, number][] = [
		[started('koda', 'Koda'), 1],
		[started('sora', 'Sora'), 2],
		[text('A1', 'koda'), 3],
		[text('B1', 'sora', 'turn-2'), 4],
		[text('A2', 'koda'), 5],
		[text('B2', 'sora', 'turn-2'), 6],
	];
	const textsOf = (turn: LiveTurn) => Object.fromEntries(turn.streams.map((stream) => [stream.agent, stream.reply.text]));

	it('keep their own text', () => {
		expect(textsOf(play(both, idleTurn()))).toEqual({ Koda: 'A1A2', Sora: 'B1B2' });
	});

	it('one finishing leaves the other one’s text alone', () => {
		const state = play([...both, [over('koda'), 7], [{ kind: 'MessageCreated', message_id: 'm1' }, 8], [{ kind: 'TurnCompleted', turn_job_id: T, message_id: 'm1' }, 9]], idleTurn());
		expect(textsOf(messageLanded(state, saved('m1', 'A1A2', 'Koda')))).toEqual({ Koda: '', Sora: 'B1B2' });
	});

	it('the same one stays the main one while both work', () => {
		const state = play(both, idleTurn());
		expect(mainStream(state)?.agent).toBe('Koda');
		expect(otherStreams(state).map((stream) => stream.agent)).toEqual(['Sora']);
	});

	it('the other one takes over once the first is done', () => {
		const state = play([...both, [over('koda'), 7], [{ kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: 'waiting', detail: null }, 8], [{ kind: 'MessageCreated', message_id: 'm1' }, 9]], idleTurn());
		expect(mainStream(messageLanded(state, saved('m1', 'A1A2', 'Koda')))?.agent).toBe('Sora');
		expect(otherStreams(messageLanded(state, saved('m1', 'A1A2', 'Koda')))).toEqual([]);
	});

	it('sending while Koda writes keeps what he has written', () => {
		const sent = turnSent(play([[started('koda', 'Koda'), 1], [text('Halaman menu', 'koda'), 2]], idleTurn()), 10);
		expect(written(sent)).toBe('Halaman menu');
		expect(written(play([[text(' selesai', 'koda'), 11]], sent))).toBe('Halaman menu selesai');
	});

	it('an agent that starts after another one is done doesn’t show the earlier one’s thinking', () => {
		const state = play(
			[
				[started('nomi', 'Nomi'), 1],
				[{ kind: 'Delta', turn_job_id: T, agent_session_id: 'nomi', event: { ThinkingDelta: { index: 0, text: 'Asking Koda.' } } }, 2],
				[{ kind: 'AgentSessionEnded', agent_session_id: 'nomi', reason: 'done' }, 3],
				[started('koda', 'Koda'), 4],
			],
			idleTurn(),
		);
		expect(mainStream(state)).toBeNull();
	});
});

describe('finished text', () => {
	const words = delta({ TextDelta: { index: 0, text: 'Menu sudah jadi.' } });
	const created = (id: string): ChatEvent => ({ kind: 'MessageCreated', message_id: id });
	const finished: [ChatEvent, number][] = [
		[words, 1],
		[delta({ Done: {} }), 2],
		[created('m1'), 3],
		[{ kind: 'TurnCompleted', turn_job_id: T, message_id: 'm1' }, 4],
	];

	it('stays until its message is loaded', () => {
		const state = play(finished);
		expect(isWorking(state)).toBe(false);
		expect(written(state)).toBe('Menu sudah jadi.');
		expect(written(messageLanded(state, saved('m1', 'Menu sudah jadi.')))).toBe('');
	});

	it('goes when its message loads before the turn says it ended', () => {
		const state = messageLanded(play(finished.slice(0, 3)), saved('m1', 'Menu sudah jadi.'));
		expect(written(state)).toBe('');
		expect(written(applyChatEvent(state, finished[3][0], 4))).toBe('');
	});

	it('stays when the message that loaded is only the thinking', () => {
		const state = messageLanded(play(finished.slice(0, 3)), saved('m1', '🧠 Cek menu dulu.'));
		expect(written(state)).toBe('Menu sudah jadi.');
	});

	it('goes with the turn’s own message, even when it was reworded on the way', () => {
		const state = messageLanded(play(finished), saved('m1', 'Rencananya sudah kusimpan.', 'Rena'));
		expect(written(state)).toBe('');
	});

	it('waits beside the next step when the crew goes on before it loaded', () => {
		const state = play([[delta({ TextDelta: { index: 0, text: 'Lanjut keranjang.' } }), 5]], play(finished.slice(0, 3)));
		expect(state.settling.map((item) => item.text)).toEqual(['Menu sudah jadi.']);
		expect(written(state)).toBe('Lanjut keranjang.');
		const landed = messageLanded(state, saved('m1', '💭 Menu sudah jadi.'));
		expect(landed.settling).toEqual([]);
		expect(written(landed)).toBe('Lanjut keranjang.');
	});

	it('that nobody saved makes room for the next step', () => {
		const state = play([[delta({ TextDelta: { index: 0, text: 'Lanjut keranjang.' } }), 5]], play(finished.slice(0, 2)));
		expect(state.settling).toEqual([]);
		expect(written(state)).toBe('Lanjut keranjang.');
	});

	describe('with a message the person sent meanwhile', () => {
		const asked = { id: 'u1', sender: 'user' as const, content: 'Tambah jam buka', agent_display_name: null };
		const noReply: ChatEvent = { kind: 'TurnCompleted', turn_job_id: T, message_id: '00000000-0000-0000-0000-000000000000' };

		it('goes when the turn ends without a message of its own', () => {
			const writing = play([[words, 1], [created('u1'), 2]]);
			expect(written(messageLanded(writing, asked))).toBe('Menu sudah jadi.');
			expect(written(applyChatEvent(messageLanded(writing, asked), noReply, 3))).toBe('');
			expect(written(messageLanded(applyChatEvent(writing, noReply, 3), asked))).toBe('');
		});

		it('doesn’t stay beside the next step', () => {
			const next = play([[words, 1], [created('u1'), 2], [delta({ Done: {} }), 3], [delta({ TextDelta: { index: 0, text: 'Lanjut.' } }), 4]]);
			expect(messageLanded(next, asked).settling).toEqual([]);
		});

		it('still waits for the reply itself', () => {
			const landed = messageLanded(play([[words, 1], [created('u1'), 2], ...finished.slice(1)]), asked);
			expect(written(landed)).toBe('Menu sudah jadi.');
			expect(written(messageLanded(landed, saved('m1', 'Menu sudah jadi.')))).toBe('');
		});
	});

	it('a turn that ends without a message of its own leaves nothing behind', () => {
		const state = play([...finished.slice(0, 2), [{ kind: 'TurnCompleted', turn_job_id: T, message_id: '00000000-0000-0000-0000-000000000000' }, 4]]);
		expect(written(state)).toBe('');
	});
});

describe('the steps of each agent', () => {
	const doing = (session: string, detail: string, subject: string): ChatEvent => ({ kind: 'AgentPhaseChanged', agent_session_id: session, phase: 'calling_tool', detail, subject });

	it('say whose they are, and don’t repeat the same one', () => {
		const state = play([
			[doing('koda', 'write_file', 'src/routes/menu/+page.svelte'), 1],
			[doing('sora', 'web_search', 'palet warung kopi'), 2],
			[doing('koda', 'write_file', 'src/routes/menu/+page.svelte'), 3],
		]);
		expect(state.activities).toEqual([
			{ by: 'koda', tool: 'write_file', target: 'src/routes/menu/+page.svelte', kind: 'edit' },
			{ by: 'sora', tool: 'web_search', target: 'palet warung kopi', kind: 'search' },
		]);
	});
});

describe('when something is slow or cut off', () => {
	const phase = (name: string, detail: string | null = null): ChatEvent => ({ kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: name, detail });
	const words = (text: string): ChatEvent => ({ kind: 'Delta', turn_job_id: T, agent_session_id: 'koda', event: { TextDelta: { index: 0, text } } });

	it('is nothing while the crew answers in time', () => {
		const state = play([[phase('thinking'), 100]]);
		expect(turnTrouble(state, true, 7000)).toBe('none');
		expect(turnTrouble(idleTurn(), false, 90_000)).toBe('none');
	});

	it('is slow after eight quiet seconds, until the first word', () => {
		const quiet = play([[phase('thinking'), 1000]]);
		expect(turnTrouble(quiet, true, 9500)).toBe('slow');
		expect(turnTrouble(applyChatEvent(quiet, words('Menu'), 9600), true, 30_000)).toBe('none');
	});

	it('is slow as soon as the backend says so, until the first word', () => {
		const said = play([[phase('thinking'), 1000], [phase('slow'), 6000]]);
		expect(turnTrouble(said, true, 6001)).toBe('slow');
		expect(turnTrouble(applyChatEvent(said, words('Menu'), 7000), true, 7001)).toBe('none');
	});

	it('a tool that takes long isn’t a slow model', () => {
		const state = play([[phase('thinking'), 1000], [phase('running_command', 'npm run build'), 2000]]);
		expect(turnTrouble(state, true, 60_000)).toBe('none');
	});

	it('is retrying while the provider is tried again', () => {
		expect(turnTrouble(play([[phase('retrying', '{}'), 1000]]), true, 1001)).toBe('retrying');
	});

	it('a lost connection comes first', () => {
		expect(turnTrouble(play([[phase('retrying', '{}'), 1000]]), false, 1001)).toBe('offline');
	});

	it('goes on where it is once the connection is back', () => {
		const before = play([[phase('thinking'), 1000], [words('Halaman menu'), 2000]]);
		const back = turnWithAgentActivity(turnResumed(before), { agent_session_id: 'koda', agent_name: 'Koda', phase: 'thinking', detail: null }, 60_000);
		expect(isWorking(back)).toBe(true);
		expect(back.startedAt).toBe(0);
		expect(back.openTurns).toEqual(['koda']);
		expect(written(turnCaughtUp(back))).toBe('Halaman menu');
	});

	it('shows only the saved reply when it was finished meanwhile', () => {
		const resumed = turnResumed(play([[words('Halaman menu'), 2000]]));
		expect(isWorking(resumed)).toBe(false);
		expect(written(resumed)).toBe('Halaman menu');
		expect(written(messageLanded(resumed, saved('m9', 'Halaman menu dan keranjang sudah jadi.')))).toBe('');
	});

	it('lets go of half a sentence nobody saved', () => {
		const resumed = turnResumed(play([[words('Halaman me'), 2000]]));
		expect(written(turnCaughtUp(messageLanded(resumed, saved('m9', 'Yang lama.'))))).toBe('');
	});
});

describe('a reply whose server stopped half way', () => {
	const words = (text: string, turn = T): ChatEvent => ({ kind: 'Delta', turn_job_id: turn, agent_session_id: 'koda', event: { TextDelta: { index: 0, text } } });
	const thinking: ChatEvent = { kind: 'AgentPhaseChanged', agent_session_id: 'koda', phase: 'thinking', detail: null };

	it('is written again from the start by the next server', () => {
		const cut = play([[words('Halaman me'), 1], [thinking, 60_000]]);
		expect(written(cut)).toBe('Halaman me');
		expect(written(play([[words('Halaman menu sudah jadi.'), 61_000]], cut))).toBe('Halaman menu sudah jadi.');
	});

	it('isn’t joined to what the same agent writes for the next message', () => {
		expect(written(play([[words('Halaman me'), 1], [words('Jam buka sudah ada.', 'turn-2'), 2]]))).toBe('Jam buka sudah ada.');
	});
});

describe('retryInfo', () => {
	it('counts down to the next attempt from the phase detail', () => {
		const detail = JSON.stringify({ attempt: 2, max: 10, retry_at: '2026-10-21T08:14:24Z' });
		expect(retryInfo(detail, Date.parse('2026-10-21T08:14:00Z'))).toEqual({ attempt: 2, max: 10, seconds: 24 });
		expect(retryInfo(detail, Date.parse('2026-10-21T08:15:00Z'))).toEqual({ attempt: 2, max: 10, seconds: 0 });
	});

	it('reads an odd detail as now', () => {
		expect(retryInfo('nope', 0)).toEqual({ attempt: 2, max: 10, seconds: 0 });
		expect(retryInfo(null, 0)).toEqual({ attempt: 2, max: 10, seconds: 0 });
	});
});
