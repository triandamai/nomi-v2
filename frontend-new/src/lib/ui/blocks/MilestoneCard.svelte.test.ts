import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import MilestoneCard from './MilestoneCard.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 640, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

const RAW_ERROR_CODE_RE = /\b(400|401|403|404|409|410|429|500|502|503)\b|ERR_/;

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('MilestoneCard', () => {
	it('supports live, previous, and failed status badges and triggers onRestore and onHistory', async () => {
		await page.viewport(1280, 800);
		const onHistory = vi.fn();
		const onRestore = vi.fn();

		const prevHost = inRoot(640, 'dark');
		await render(MilestoneCard, {
			target: prevHost,
			props: {
				version: 'v2',
				title: 'Matcha Oat Latte & inventory count',
				time: '11:20',
				duration: '2.1s',
				status: 'previous',
				onHistory,
				onRestore,
			},
		});
		expect(prevHost.textContent).toContain('Previous');
		await userEvent.click(page.getByRole('button', { name: 'History' }));
		expect(onHistory).toHaveBeenCalledTimes(1);
		await userEvent.click(page.getByRole('button', { name: 'Restore' }));
		expect(onRestore).toHaveBeenCalledTimes(1);
		prevHost.remove();

		const failedHost = inRoot(640, 'light');
		await render(MilestoneCard, {
			target: failedHost,
			props: {
				version: 'v4',
				title: 'Checkout receipt template update',
				status: 'failed',
				onHistory: vi.fn(),
				onRestore: vi.fn(),
			},
		});
		expect(failedHost.textContent).toContain('Needs attention');
		expect(failedHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});

	it('renders full-width 1-button and 50/50 2-button >=44px mobile footers with zero overflow at 360px and 320px', async () => {
		await page.viewport(390, 844);

		const oneBtnHost = inRoot(360, 'dark');
		await render(MilestoneCard, {
			target: oneBtnHost,
			props: {
				version: 'v3',
				title: 'QRIS dynamic receipt & void order action for Warung Kopi Nusantara',
				status: 'live',
				onHistory: vi.fn(),
			},
		});
		const singleBtn = oneBtnHost.querySelector('.mc-actions button') as HTMLElement;
		expect(singleBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(singleBtn.getBoundingClientRect().width).toBeGreaterThan(300);
		expect(oneBtnHost.scrollWidth).toBeLessThanOrEqual(oneBtnHost.clientWidth);
		oneBtnHost.remove();

		for (const width of [360, 320]) {
			const twoBtnHost = inRoot(width, 'light');
			await render(MilestoneCard, {
				target: twoBtnHost,
				props: {
					version: 'v2',
					title: 'Warung Kopi Nusantara Spesialti Cabang Kemang Timur menu update',
					status: 'previous',
					onHistory: vi.fn(),
					onRestore: vi.fn(),
				},
			});
			const btns = Array.from(twoBtnHost.querySelectorAll('.mc-actions button')) as HTMLElement[];
			expect(btns).toHaveLength(2);
			for (const btn of btns) {
				expect(btn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}
			expect(Math.abs(btns[0].getBoundingClientRect().top - btns[1].getBoundingClientRect().top)).toBeLessThanOrEqual(2);
			expect(Math.abs(btns[0].getBoundingClientRect().width - btns[1].getBoundingClientRect().width)).toBeLessThanOrEqual(2);
			expect(twoBtnHost.scrollWidth).toBeLessThanOrEqual(twoBtnHost.clientWidth);
			twoBtnHost.remove();
		}
	});
});
