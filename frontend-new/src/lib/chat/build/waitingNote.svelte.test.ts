import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import WaitingNote from './WaitingNote.svelte';

async function draw(props: Record<string, unknown>) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	document.body.append(target);
	return { target, view: await render(WaitingNote, { target, props: { name: 'Koda', ...props } as never }) };
}

describe('WaitingNote', () => {
	it('a waiting message can be taken back', async () => {
		const onback = vi.fn();
		await draw({ state: 'next', onback });
		await expect.element(page.getByText(m.waiting_next({ name: 'Koda' }))).toBeVisible();
		await page.getByRole('button', { name: m.waiting_back() }).click();
		expect(onback).toHaveBeenCalledOnce();
	});

	it('taken is said once, in place', async () => {
		const { target, view } = await draw({ state: 'next', onback: vi.fn() });
		const said = target.querySelector('[role="status"]')!;
		await view.rerender({ state: 'taken' });
		await expect.element(page.getByText(m.waiting_taken({ name: 'Koda' }))).toBeVisible();
		expect(target.querySelector('[role="status"]')).toBe(said);
		expect(target.querySelector('button')).toBeNull();
		expect(target.textContent?.split(m.waiting_taken({ name: 'Koda' }))).toHaveLength(2);
	});

	it('has nothing to take back on someone else’s message', async () => {
		const { target } = await draw({ state: 'next' });
		expect(target.querySelector('button')).toBeNull();
	});
});
