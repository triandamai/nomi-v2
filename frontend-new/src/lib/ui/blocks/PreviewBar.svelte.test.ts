import { createRawSnippet } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import PreviewBar from './PreviewBar.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 1200, theme: 'dark' | 'light' = 'dark'): HTMLElement {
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

describe('PreviewBar', () => {
	it('supports filtered tabs, version popover, Share, Export, Console toggle, presence snippet, and publishing state on desktop', async () => {
		await page.viewport(1280, 800);
		const onVersion = vi.fn();
		const onShare = vi.fn();
		const onExport = vi.fn();
		const onToggleConsole = vi.fn();
		const onPublish = vi.fn();
		const presence = createRawSnippet(() => ({
			render: () => '<span data-test-presence>Sari online</span>',
		}));

		const host = inRoot(1100, 'dark');
		await render(PreviewBar, {
			target: host,
			props: {
				appName: 'Warung Kopi POS',
				version: 'v4',
				versions: [
					{ id: 'v4', label: 'v4', summary: 'QRIS receipt', time: '14:04', current: true },
					{ id: 'v3', label: 'v3', summary: 'Menu categories', time: '11:20' },
				],
				tabs: ['preview', 'code'],
				consoleOpen: false,
				consoleErrors: 2,
				presence,
				onVersion,
				onShare,
				onExport,
				onToggleConsole,
				onPublish,
			},
		});

		await expect.element(page.getByRole('tab', { name: 'Preview' })).toBeVisible();
		await expect.element(page.getByRole('tab', { name: 'Code' })).toBeVisible();
		expect(host.querySelector('[role="tab"]')).not.toBeNull();
		expect(host.textContent).not.toContain('Design');
		expect(host.querySelector('[data-test-presence]')?.textContent).toBe('Sari online');

		await userEvent.click(page.getByRole('button', { name: /v4/i }));
		await expect.element(page.getByRole('dialog', { name: 'Version history' })).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: /v3/i }));
		expect(onVersion).toHaveBeenCalledWith('v3');

		await userEvent.click(page.getByRole('button', { name: 'Share URL' }));
		expect(onShare).toHaveBeenCalledTimes(1);

		await userEvent.click(page.getByRole('button', { name: 'Export repo' }));
		expect(onExport).toHaveBeenCalledTimes(1);

		const consoleBtn = host.querySelector('.pb-desk [data-pb-console]') as HTMLElement;
		expect(consoleBtn).not.toBeNull();
		expect(consoleBtn.textContent).toContain('2');
		await userEvent.click(page.elementLocator(consoleBtn));
		expect(onToggleConsole).toHaveBeenCalledTimes(1);

		await userEvent.click(host.querySelector('.pb-desk .pb-publish') as HTMLElement);
		expect(onPublish).toHaveBeenCalledTimes(1);
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
	});

	it('disables Publish and marks aria-busy while publishing or publishDisabled', async () => {
		await page.viewport(1280, 800);
		const onPublish = vi.fn();
		const host = inRoot(1000, 'light');
		await render(PreviewBar, {
			target: host,
			props: { publishing: true, onPublish },
		});

		const pubBtn = host.querySelector('.pb-desk .pb-publish') as HTMLButtonElement;
		expect(pubBtn.disabled).toBe(true);
		expect(pubBtn.getAttribute('aria-busy')).toBe('true');
		expect(pubBtn.textContent).toContain('Publishing');
	});

	it('renders mobile bar with backHref, dynamic stageLabel, >=44px touch targets, and zero overflow at 360px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const onTools = vi.fn();
			const onToggleConsole = vi.fn();
			const host = inRoot(width, 'dark');
			await render(PreviewBar, {
				target: host,
				props: {
					appName: 'Warung Kopi Nusantara Cabang Kemang Timur',
					backHref: '/projects',
					stageLabel: 'Database',
					consoleErrors: 1,
					onTools,
					onToggleConsole,
				},
			});

			const backLink = host.querySelector('.pb-mobile a[href="/projects"]') as HTMLElement;
			expect(backLink).not.toBeNull();
			expect(backLink.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(backLink.getBoundingClientRect().width).toBeGreaterThanOrEqual(44);

			const toolsBtn = host.querySelector('.pb-mobile [aria-label="Workspace tools"]') as HTMLElement;
			expect(toolsBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

			const publishBtn = host.querySelector('.pb-mobile .pb-publish') as HTMLElement;
			expect(publishBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

			const stageTab = page.getByRole('tab', { name: 'Database' });
			await expect.element(stageTab).toBeVisible();
			expect(stageTab.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

			const consoleBtn = host.querySelector('.pb-mobile [aria-label="Toggle console"]') as HTMLElement;
			expect(consoleBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			await userEvent.click(page.elementLocator(consoleBtn));
			expect(onToggleConsole).toHaveBeenCalledTimes(1);

			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});

	it('keeps zero horizontal overflow at realistic split-stage widths (600px and 720px) with all controls and presence active', async () => {
		await page.viewport(1280, 800);
		for (const width of [600, 720]) {
			const presence = createRawSnippet(() => ({
				render: () =>
					'<div style="display:inline-flex;align-items:center;gap:4px"><span>BS</span><span>MW</span><span>RP</span><span>DR</span><span>+2</span></div>',
			}));
			const host = inRoot(width, 'light');
			await render(PreviewBar, {
				target: host,
				props: {
					appName: 'Warung Kopi POS',
					backHref: '/projects',
					version: 'v4',
					versions: [
						{ id: 'v4', label: 'v4', summary: 'QRIS receipt', time: '14:04', current: true },
					],
					unpublishedChanges: 3,
					consoleErrors: 2,
					presence,
					onVersion: vi.fn(),
					onShare: vi.fn(),
					onExport: vi.fn(),
					onToggleConsole: vi.fn(),
					onPublish: vi.fn(),
				},
			});

			const shell = host.querySelector('.pb-shell') as HTMLElement;
			const desk = host.querySelector('.pb-desk') as HTMLElement;
			expect(desk.scrollWidth).toBeLessThanOrEqual(shell.clientWidth);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			const pubBtn = host.querySelector('.pb-desk .pb-publish') as HTMLElement;
			expect(pubBtn.getBoundingClientRect().right).toBeLessThanOrEqual(
				shell.getBoundingClientRect().right + 1,
			);
			host.remove();
		}
	});

	it('renders an optional full-width banner slot below the bar while keeping desktop bar height <= 56px', async () => {
		await page.viewport(1280, 800);
		const presence = createRawSnippet(() => ({
			render: () => '<span data-avatars-only>BS MW +2</span>',
		}));
		const banner = createRawSnippet(() => ({
			render: () => '<div role="status" data-follow-banner>Following Mega Wijaya · Stop following</div>',
		}));
		const host = inRoot(1100, 'light');
		await render(PreviewBar, {
			target: host,
			props: {
				presence,
				banner,
				onPublish: vi.fn(),
			},
		});

		const desk = host.querySelector('.pb-desk') as HTMLElement;
		expect(desk.getBoundingClientRect().height).toBeLessThanOrEqual(56);
		const bannerEl = host.querySelector('.pb-banner [data-follow-banner]') as HTMLElement;
		expect(bannerEl).not.toBeNull();
		expect(bannerEl.getBoundingClientRect().top).toBeGreaterThanOrEqual(
			desk.getBoundingClientRect().bottom - 1,
		);
	});

	it('supports flush surface, radio tabRole in Preview|Code|Design order, borderless device group, and zero clip on tight Indonesian tablet widths', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(520, 'light');
		await render(PreviewBar, {
			target: host,
			props: {
				surface: 'flush',
				tabRole: 'radio',
				tabsAriaLabel: 'Tampilan',
				tabLabels: { preview: 'Pratinjau', code: 'Kode', design: 'Desain' },
				tabs: ['preview', 'code', 'design'],
				activeTab: 'preview',
				device: 'desktop',
				showDeviceToggle: true,
				shareLabel: 'Bagikan',
				exportLabel: 'Ekspor repo',
				onShare: vi.fn(),
				onExport: vi.fn(),
				onPublish: vi.fn(),
			},
		});

		const shell = host.querySelector('.pb-shell[data-surface="flush"]') as HTMLElement;
		expect(shell).not.toBeNull();
		expect(getComputedStyle(shell).borderTopWidth).toBe('0px');

		const radios = Array.from(shell.querySelectorAll('[role="radio"]')) as HTMLElement[];
		expect(radios.map((el) => el.textContent?.trim())).toEqual(['Pratinjau', 'Kode', 'Desain']);

		const deviceGroup = shell.querySelector('.pb-device') as HTMLElement;
		expect(getComputedStyle(deviceGroup).borderTopWidth).toBe('0px');

		const desk = shell.querySelector('.pb-desk') as HTMLElement;
		expect(getComputedStyle(desk).display).not.toBe('none');
		expect(desk.scrollWidth).toBeLessThanOrEqual(shell.clientWidth + 1);
		for (const btn of Array.from(desk.querySelectorAll('button')) as HTMLElement[]) {
			const r = btn.getBoundingClientRect();
			if (r.width > 0) expect(r.right).toBeLessThanOrEqual(shell.getBoundingClientRect().right + 1);
		}
	});
});
