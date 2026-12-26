import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { openQuestions } from './openQuestions';
import { threadEntries } from './thread';

let clock = 0;
const asks = (question: string, blocking?: boolean): RenderedMessage => {
	clock += 1;
	return {
		id: `m${clock}`,
		sender: 'assistant',
		content: question,
		content_html: '',
		content_blocks: [{ kind: 'questions', ...(blocking !== undefined && { blocking }), questions: [{ question, options: [{ label: 'Ya' }, { label: 'Tidak' }] }] }] as never,
		created_at: new Date(Date.UTC(2026, 11, 21, 7, 0, clock)).toISOString(),
		my_feedback: null,
		agent_display_name: 'Koda',
		memory_count: 0,
	} as RenderedMessage;
};
const open = (...messages: RenderedMessage[]) => openQuestions(threadEntries(messages, { locale: 'id', now: new Date('2026-12-21T08:00:00Z'), timeZone: 'UTC', newFromId: null }), 'id');

describe('openQuestions', () => {
	it('puts the latest question that stops the work in the message box', () => {
		expect(open(asks('Siapa yang pakai?'))?.asked).toEqual(['Siapa yang pakai?']);
	});

	it('leaves the message box free for a question that doesn’t', () => {
		expect(open(asks('Bayar pakai apa?', false))).toBeNull();
		expect(open(asks('Siapa yang pakai?', true), asks('Bayar pakai apa?', false))?.asked).toEqual(['Siapa yang pakai?']);
	});

	it('keeps the crew’s opening line when it is all the reply says', () => {
		const opened = asks('Bulan apa?');
		opened.content_blocks = [{ ...opened.content_blocks![0], intro: 'Satu hal dulu' }] as never;
		expect(open(opened)?.questions[0].helper).toBeUndefined();
		opened.content = '';
		expect(open(opened)?.questions[0].helper).toBe('Satu hal dulu');
	});
});
