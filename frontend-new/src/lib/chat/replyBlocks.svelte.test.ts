import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { replyBlocks } from '$lib/adapters/blocks';
import type { RenderedMessage } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';
import ReplyBlocks from './ReplyBlocks.svelte';

function backend(status = 200) {
	const calls: { url: string; method: string; body: unknown }[] = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string, init: RequestInit = {}) => {
			calls.push({ url, method: init.method ?? 'GET', body: init.body ? JSON.parse(String(init.body)) : undefined });
			return Response.json(status === 200 ? { id: 'm1' } : { error: 'failed' }, { status });
		}),
	);
	return calls;
}

const message = (blocks: Record<string, unknown>[]) => ({ id: 'm1', sender: 'assistant', agent_display_name: 'Koda', content: '', content_html: '', content_blocks: blocks, created_at: '2026-12-21T07:00:00Z' }) as unknown as RenderedMessage;

async function draw(blocks: Record<string, unknown>[], extra: Record<string, unknown> = {}) {
	await page.viewport(420, 800);
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = '400px';
	document.body.append(target);
	const onsend = vi.fn();
	const onreload = vi.fn(async () => {});
	const props = { blocks: replyBlocks(message(blocks), { language: 'id' }), api: '/chat/c1/api', messageId: 'm1', agentName: 'Koda', language: 'id', now: new Date('2026-12-21T07:01:00Z'), working: true, latest: true, onsend, onreload, ...extra };
	return { target, onsend, onreload, view: await render(ReplyBlocks, { target, props }) };
}

const question = { id: 'q1', question: 'Bayar pakai apa?', options: [{ label: 'Tunai + QRIS', recommended: true }, { label: 'Tunai saja' }] };

afterEach(() => vi.unstubAllGlobals());

describe('a question Koda asks while Koda keeps working', () => {
	it('keeps the answer on the card and sends no message', async () => {
		const calls = backend();
		const { onsend, onreload } = await draw([{ kind: 'questions', blocking: false, questions: [question] }]);
		await page.getByRole('button', { name: 'Tunai saja' }).click();
		await page.getByRole('button', { name: m.choice_go_on() }).click();
		await vi.waitFor(() => expect(onreload).toHaveBeenCalled());
		expect(calls).toEqual([{ url: '/chat/c1/api/messages/m1/answers', method: 'POST', body: { answers: [{ question_id: 'q1', values: ['Tunai saja'] }] } }]);
		expect(onsend).not.toHaveBeenCalled();
	});

	it('says so when the answer couldn’t be kept', async () => {
		backend(500);
		await draw([{ kind: 'questions', blocking: false, questions: [question] }]);
		await page.getByRole('button', { name: m.choice_go_on() }).click();
		await expect.element(page.getByRole('alert')).toHaveTextContent(m.choice_not_sent());
	});

	it('still points to the message box for a question that stops the work', async () => {
		backend();
		await draw([{ kind: 'questions', questions: [question] }], { working: false });
		await expect.element(page.getByText(m.clarify_waiting())).toBeVisible();
	});
});
