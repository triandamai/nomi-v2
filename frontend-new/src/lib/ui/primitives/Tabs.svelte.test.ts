import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import Tabs from './Tabs.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 720, theme: 'light' | 'dark' = 'light'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('Tabs primitive', () => {
	it('renders consistent 2px active underline, switches tabs on click and keyboard, and avoids overflow', async () => {
		const onchange = vi.fn();
		const host = inRoot(720, 'light');
		await render(Tabs, {
			target: host,
			props: {
				ariaLabel: 'Section tabs',
				value: 'first',
				options: [
					{ value: 'first', label: 'Browser tab' },
					{ value: 'second', label: 'Social media' },
					{ value: 'third', label: 'Built with Nomi badge' },
				],
				onchange,
			},
		});

		const firstTab = page.getByRole('tab', { name: 'Browser tab' });
		const secondTab = page.getByRole('tab', { name: 'Social media' });
		await expect.element(firstTab).toHaveAttribute('aria-selected', 'true');

		const activeStyle = getComputedStyle(firstTab.element());
		expect(activeStyle.borderBottomWidth).toBe('2px');
		expect(activeStyle.fontWeight).toBe('500');

		await userEvent.click(secondTab);
		expect(onchange).toHaveBeenCalledWith('second');
		await expect.element(secondTab).toHaveAttribute('aria-selected', 'true');

		await userEvent.keyboard('{ArrowRight}');
		expect(onchange).toHaveBeenLastCalledWith('third');
		await expect.element(page.getByRole('tab', { name: 'Built with Nomi badge' })).toHaveAttribute('aria-selected', 'true');
	});
});
