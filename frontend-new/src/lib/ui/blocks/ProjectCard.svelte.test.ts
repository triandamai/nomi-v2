import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import ProjectCard from './ProjectCard.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width: number, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.padding = '12px';
	host.style.boxSizing = 'border-box';
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
	vi.restoreAllMocks();
});

describe('ProjectCard ($lib/ui/blocks/ProjectCard)', () => {
	it('renders /redesign desktop card with direct title link, auto-width Export + Open workspace, and menuOpen elevation', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(430, 'dark');
		await render(ProjectCard, {
			target: host,
			props: {
				name: 'Warung Kopi Menu',
				url: 'warung-kopi.nomi.build',
				urlHref: 'https://warung-kopi.nomi.build',
				href: '/projects/p-live',
				summary: 'Daily coffee menu and QRIS pre-order app',
				status: 'live',
				statusLabel: 'Live · v3',
				exportHref: '/projects/p-live?open=export',
				metaItems: ['14 files', '3 versions', 'Updated 2m ago'],
				menuOpen: true,
			},
		});

		const card = host.querySelector('article[data-pj-card="true"]') as HTMLElement;
		expect(card).not.toBeNull();
		expect(card.getAttribute('data-menu-open')).toBe('true');
		expect(Number(getComputedStyle(card).zIndex)).toBeGreaterThanOrEqual(30);

		const titleLink = page.getByRole('heading', { level: 3 }).getByRole('link', { name: 'Warung Kopi Menu' });
		await expect.element(titleLink).toHaveAttribute('href', '/projects/p-live');

		const exportLink = page.getByRole('link', { name: 'Export' });
		const openLink = page.getByRole('link', { name: 'Open workspace' });
		await expect.element(exportLink).toHaveAttribute('href', '/projects/p-live?open=export');
		await expect.element(openLink).toHaveAttribute('href', '/projects/p-live');

		const cardWidth = card.getBoundingClientRect().width;
		expect(exportLink.element().getBoundingClientRect().width).toBeLessThan(cardWidth * 0.45);
		expect(openLink.element().getBoundingClientRect().width).toBeLessThan(cardWidth * 0.45);
	});

	it('upgrades card footer buttons to >=44px equal-width thumb targets below 340px with zero overflow at 320px', async () => {
		await page.viewport(320, 568);
		const onAction = vi.fn();
		const host = inRoot(320, 'light');
		await render(ProjectCard, {
			target: host,
			props: {
				name: 'Bakery POS & Dough Tracker',
				url: 'Not published yet',
				href: '/projects/p-attn',
				summary: 'Needs confirmation on daily checkout rounding rules',
				status: 'attention',
				statusLabel: 'Needs attention',
				statusTone: 'warn',
				exportHref: '/projects/p-attn?open=export',
				actionLabel: 'Answer',
				actionTone: 'accent',
				onAction,
			},
		});

		const exportLink = page.getByRole('link', { name: 'Export' });
		const answerBtn = page.getByRole('button', { name: 'Answer' });
		expect(exportLink.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(answerBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

		await userEvent.click(answerBtn);
		expect(onAction).toHaveBeenCalledTimes(1);
	});
});
