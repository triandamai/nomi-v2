import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import WorkLine from './WorkLine.svelte';

const page1 = (state: 'done' | 'running' | 'waiting') => ({ text: 'Menu', state, path: '/menu' });
const page2 = (state: 'done' | 'running' | 'waiting') => ({ text: 'Laporan', state, path: '/laporan' });

async function draw(props: Record<string, unknown>) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = '400px';
	document.body.append(target);
	const onopen = vi.fn();
	const view = await render(WorkLine, { target, props: { agent: 'koda', working: true, tookMs: 0, onopen, ...props } as never });
	return { target, onopen, view };
}

describe('WorkLine', () => {
	it('the list updates in place', async () => {
		const { target, view } = await draw({ items: [page1('running'), page2('waiting')] });
		const first = target.querySelector('li');
		await view.rerender({ items: [page1('done'), page2('running')] });
		expect(target.querySelector('li')).toBe(first);
		expect(target.querySelectorAll('ul')).toHaveLength(1);
		expect(first?.dataset.state).toBe('done');
	});

	it('a screen reader hears a finished page once', async () => {
		const { target, view } = await draw({ items: [page1('running'), page2('waiting')] });
		const said = target.querySelector('[role="status"]')!;
		expect(said.textContent).toBe('');
		await view.rerender({ items: [page1('done'), page2('running')] });
		await vi.waitFor(() => expect(said.textContent).toBe(m.build_page_done({ name: 'Menu' })));
		const seen: (string | null)[] = [];
		new MutationObserver(() => seen.push(said.textContent)).observe(said, { childList: true, characterData: true, subtree: true });
		await view.rerender({ items: [page1('done'), { ...page2('running') }] });
		await view.rerender({ items: [page1('done'), page2('done')] });
		await vi.waitFor(() => expect(said.textContent).toBe(m.build_page_done({ name: 'Laporan' })));
		expect(seen).toEqual([m.build_page_done({ name: 'Laporan' })]);
	});

	it('opens a finished page in the app, and only a finished one', async () => {
		const { onopen } = await draw({ items: [page1('done'), page2('running')] });
		await page.getByRole('button', { name: m.build_page_open({ name: 'Menu' }) }).click();
		expect(onopen).toHaveBeenCalledWith('/menu');
		expect(page.getByRole('button', { name: m.build_page_open({ name: 'Laporan' }) }).elements()).toHaveLength(0);
	});

	it('folds into one line when he is done, and opens again', async () => {
		const { target, view } = await draw({ items: [page1('done'), page2('done')] });
		await view.rerender({ working: false, tookMs: 3 * 60_000 + 20_000 });
		const line = page.getByRole('button', { name: m.build_took({ what: m.build_pages({ count: '2' }), time: m.build_minutes({ count: '3' }) }) });
		await expect.element(line).toHaveAttribute('aria-expanded', 'false');
		await vi.waitFor(() => expect(target.querySelector('ul')).toBeNull());
		await line.click();
		await expect.element(page.getByRole('button', { name: m.build_page_open({ name: 'Menu' }) })).toBeVisible();
	});

	it('says how far he got when he stopped halfway, with nothing still turning', async () => {
		const { target } = await draw({ items: [page1('done'), page2('running')], working: false, tookMs: 20_000 });
		await expect.element(page.getByText(m.build_took({ what: m.build_pages_of({ done: '1', count: '2' }), time: m.build_moment() }))).toBeVisible();
		expect(target.querySelector('[data-state="running"]')).toBeNull();
	});
});
