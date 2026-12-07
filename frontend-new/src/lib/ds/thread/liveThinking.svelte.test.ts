import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import LiveThinking from './LiveThinking.svelte';
import { tokenColor } from '../test-utils';

// Design System / Chat responses → Board / Live thinking (VdFcJ): Chat / Live Thinking / Closed
// (eVd8U) and Open (iVPyn), working and finished.
const text = 'You asked why October spending feels high.\n\nFood is the jump: Rp 2,1 jt vs Rp 1,4 jt.\n\nChecking the weekday orders before I say it…';
const long = Array.from({ length: 30 }, (_, n) => `Step ${n + 1}: reading Dana's October records for the GoFood orders.`).join('\n\n');

describe('LiveThinking', () => {
	it('draws the closed row as the pen does: the spinner, the label, the count in mono, the chevron', async () => {
		const { container } = await render(LiveThinking, { live: true, label: 'Thinking', count: 89, text });
		const button = page.getByRole('button', { name: /Thinking/ });
		await expect.element(button).toHaveAttribute('aria-expanded', 'false');
		const style = getComputedStyle(button.element());
		expect(style.columnGap).toBe('6px');
		expect([style.paddingTop, style.paddingBottom]).toEqual(['4px', '4px']);
		const label = page.getByText('Thinking', { exact: true }).element();
		expect(getComputedStyle(label).fontSize).toBe('13px');
		expect(getComputedStyle(label).color).toBe(tokenColor('nm-text-2'));
		const count = page.getByText('(89)').element();
		expect(getComputedStyle(count).fontFamily).toMatch(/Geist Mono/);
		expect(getComputedStyle(count).fontSize).toBe('11px');
		expect(getComputedStyle(count).color).toBe(tokenColor('nm-text-3'));
		expect(container.querySelector('[data-part="spinner"]')).not.toBeNull();
		expect(container.querySelector('[data-part="thinking-body"]')).toBeNull();
	});

	it('says the count in words to a screen reader', async () => {
		await render(LiveThinking, { live: true, label: 'Thinking', count: 89, text });
		await expect.element(page.getByRole('button', { name: 'Thinking 89 words so far' })).toBeInTheDocument();
	});

	it('opens to the paragraphs behind a left rule, 8 under the row, and closes again', async () => {
		await render(LiveThinking, { live: true, label: 'Thinking', count: 214, text });
		const button = page.getByRole('button', { name: /Thinking/ });
		await button.click();
		await expect.element(button).toHaveAttribute('aria-expanded', 'true');
		const body = document.querySelector('[data-part="thinking-body"]') as HTMLElement;
		const style = getComputedStyle(body);
		expect(style.borderLeftWidth).toBe('1px');
		expect(style.borderLeftColor).toBe(tokenColor('nm-border-strong'));
		expect(body.getBoundingClientRect().top - button.element().getBoundingClientRect().bottom).toBe(8);
		const paragraphs = body.querySelectorAll('p');
		expect(paragraphs).toHaveLength(3);
		expect(getComputedStyle(paragraphs[0]).lineHeight).toBe('21px');
		expect(paragraphs[1].getBoundingClientRect().top - paragraphs[0].getBoundingClientRect().bottom).toBe(10);
		await button.click();
		expect(document.querySelector('[data-part="thinking-body"]')).toBeNull();
	});

	it('holds a long stream at 240 and at its newest line while it’s live', async () => {
		const { rerender } = await render(LiveThinking, { live: true, label: 'Thinking', count: 300, text: long, open: true });
		const body = document.querySelector('[data-part="thinking-body"]') as HTMLElement;
		expect(body.getBoundingClientRect().height).toBe(240);
		await expect.poll(() => body.scrollTop + body.clientHeight).toBeGreaterThanOrEqual(body.scrollHeight - 1);
		await rerender({ text: `${long}\n\nOne more line.` });
		await expect.poll(() => body.scrollTop + body.clientHeight).toBeGreaterThanOrEqual(body.scrollHeight - 1);
	});

	it('leaves the stream where the person scrolled it', async () => {
		const { rerender } = await render(LiveThinking, { live: true, label: 'Thinking', count: 300, text: long, open: true });
		const body = document.querySelector('[data-part="thinking-body"]') as HTMLElement;
		await expect.poll(() => body.scrollTop).toBeGreaterThan(0);
		body.scrollTop = 0;
		body.dispatchEvent(new Event('scroll'));
		await rerender({ text: `${long}\n\nOne more line.` });
		await new Promise((resolve) => requestAnimationFrame(resolve));
		expect(body.scrollTop).toBe(0);
	});

	it('wears the brain once finished, with its time and count, and reads its words', async () => {
		const { container } = await render(LiveThinking, { label: 'Thought for 20s', count: 461, text });
		await expect.element(page.getByRole('button', { name: 'Thought for 20s 461 words' })).toBeInTheDocument();
		expect(container.querySelector('[data-part="spinner"]')).toBeNull();
		expect(container.querySelector('[data-part="brain"]')).not.toBeNull();
	});
});
