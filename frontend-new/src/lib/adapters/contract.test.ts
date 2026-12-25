import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parseChatEvent } from '$lib/chat/events';
import { threadEntries } from '$lib/chat/thread';
import type { QueuedAsk } from '$lib/projects/asks';
import { lastAnswer, sandboxView } from '$lib/projects/sandbox';
import type { RenderedMessage, SandboxStatus, SendResult } from './api';
import { replyBlocks } from './blocks';
import { planParts, previewReady, projectModes, type PlanParts } from './build';

const FOLDER = new URL('../../../../backend/contracts/build/', import.meta.url);
const example = <T = Record<string, unknown>>(name: string): T => JSON.parse(readFileSync(new URL(`${name}.json`, FOLDER), 'utf8')) as T;

const saying = (...content_blocks: { kind: string }[]): RenderedMessage => ({
	id: 'm1',
	sender: 'assistant',
	content: 'Aku mulai dari halaman Menu.',
	content_html: '<p>Aku mulai dari halaman Menu.</p>',
	content_blocks,
	created_at: '2027-01-12T03:00:00Z',
	my_feedback: null,
	agent_display_name: 'Koda',
	memory_count: 0,
});
const drawn = (...blocks: { kind: string }[]) => replyBlocks(saying(...blocks), { language: 'id' });

const READ: Record<string, () => void> = {
	'agent-slow': () => expect(parseChatEvent(JSON.stringify(example('agent-slow')))).toMatchObject({ kind: 'AgentPhaseChanged', phase: 'slow', agent_display_name: 'Koda' }),
	'answer-questions': () => expect(example('answer-questions')).toEqual({ answers: [{ question_id: 'q1', values: ['Tunai saja'] }] }),
	'build-ready': () =>
		expect(drawn(example('build-ready'))).toEqual([{ kind: 'ready', key: 'm1-0', version: 12, first: true, pages: [{ name: 'Menu', path: '/menu' }], leftOut: ['Stok bahan'], problems: [] }]),
	'message-sent': () => {
		const sent = example<SendResult>('message-sent');
		expect([sent.taken, sent.user_message.content]).toEqual(['next', 'tombolnya lebih besar']);
	},
	'plan-build': () => expect(example('plan-build')).toEqual({ version: 1 }),
	'plan-build-answer': () => expect(Object.keys(example('plan-build-answer')).sort()).toEqual(['turn_job_id', 'user_message_id']),
	'plan-edit': () => {
		const { parts } = example<{ parts: PlanParts }>('plan-edit');
		expect(planParts(parts)).toEqual(parts);
	},
	plan: () => {
		const plan = example<{ kind: string; plan_id: string; agent_session_id: string; title: string; version: number; parts: PlanParts }>('plan');
		expect(drawn(plan)).toEqual([{ kind: 'plan', key: 'm1-0', planId: plan.plan_id, agentSessionId: plan.agent_session_id, title: plan.title, version: 1, parts: plan.parts, started: false }]);
		const begun = { ...plan, started: true };
		expect(drawn(begun)).toEqual([expect.objectContaining({ started: true })]);
	},
	'preview-ready': () => expect(previewReady(example('preview-ready'))).toEqual({ version: 12, ok: true }),
	'project-modes': () => expect(projectModes(example('project-modes'))).toEqual({ build_order: 'build_first', chat_mode: 'build' }),
	questions: () =>
		expect(drawn(example<{ kind: string }>('questions'))).toMatchObject([
			{
				kind: 'clarify',
				blocking: false,
				messageId: 'm1',
				asked: ['Bayar pakai apa?'],
				ids: ['q1'],
				answers: [null],
				questions: [{ title: 'Bayar pakai apa?', multiple: false, options: [{ title: 'Tunai + QRIS', recommended: true }, { title: 'Tunai saja' }] }],
			},
		]),
	queue: () => {
		const queue = example<{ asks: QueuedAsk[]; ahead: number; fixing: { free: boolean } }>('queue');
		expect(queue.fixing).toEqual({ free: true });
		expect([queue.ahead, queue.asks.map((ask) => [ask.when, ask.state, ask.message_id?.slice(-2)])]).toEqual([2, [['next', 'next', '11'], ['after', 'queued', '12']]]);
	},
	sandbox: () => {
		const status = example<SandboxStatus>('sandbox');
		expect([sandboxView(status), status.starter, lastAnswer(status)]).toEqual([{ phase: 'running', previewUrl: 'https://preview.example', error: null }, true, { version: 12, ok: true }]);
	},
	'send-message': () => expect(example('send-message')).toEqual({ text: 'tombolnya lebih besar', left_out: [], mode: 'build', when: 'next' }),
};

describe('what the backend sends', () => {
	const files = readdirSync(FOLDER).filter((file) => file.endsWith('.json')).map((file) => file.slice(0, -5));

	it('has a reader for every example', () => expect(files.sort()).toEqual(Object.keys(READ).sort()));

	describe('every contract example is read without losing a field', () => {
		it.each(Object.keys(READ))('%s', (name) => READ[name]());
	});

	it('a question card from last month still draws', () => {
		const old = { kind: 'questions', intro: 'Dua hal dulu', questions: [{ question: 'Bayar pakai apa?', helper: null, options: [{ label: 'Tunai', detail: null, recommended: true }], multiple: false }] };
		expect(drawn(old)).toMatchObject([{ kind: 'clarify', blocking: true, title: 'Dua hal dulu', ids: [''], answers: [null], questions: [{ options: [{ title: 'Tunai', recommended: true }] }] }]);
	});

	it('a plan from last month has no parts', () => {
		expect(drawn({ kind: 'plan', plan_id: 'p', agent_session_id: 'a', title: 'Kasir' } as { kind: string })).toMatchObject([{ kind: 'plan', parts: null, version: 1 }]);
	});

	it('an unknown card shows its text', () => {
		const message = saying({ kind: 'something_from_next_year' });
		const [, entry] = threadEntries([message], { locale: 'id', now: new Date('2027-01-12T04:00:00Z'), newFromId: null });
		expect(entry).toMatchObject({ type: 'reply', quiet: false, message: { content: 'Aku mulai dari halaman Menu.' } });
		expect(drawn({ kind: 'something_from_next_year' })).toEqual([]);
	});
});
