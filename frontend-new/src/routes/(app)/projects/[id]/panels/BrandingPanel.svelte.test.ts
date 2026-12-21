import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import BrandingPanel from './BrandingPanel.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 920, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.padding = '16px';
	host.style.boxSizing = 'border-box';
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('BrandingPanel (FE + BE branding flow)', () => {
	it('renders loading and error states cleanly without raw error codes', async () => {
		await page.viewport(960, 800);
		const target = inRoot(720, 'dark');
		const onRetry = vi.fn();
		const { rerender } = await render(BrandingPanel, {
			target,
			props: { loading: true },
		});
		expect(target.querySelector('[role="status"]')).not.toBeNull();

		await rerender({ loading: false, failed: true, onRetry });
		await userEvent.click(page.getByRole('button', { name: /try again/i }));
		expect(onRetry).toHaveBeenCalledTimes(1);
		expect(target.textContent ?? '').not.toMatch(/\b(400|403|404|500|502|503)\b|ERR_/i);
	});

	it('updates browser tab live preview, switches across all 4 tabs, and saves payload', async () => {
		await page.viewport(980, 800);
		const target = inRoot(920, 'light');
		const onSave = vi.fn();
		const onUploadIcon = vi.fn();
		render(BrandingPanel, {
			target,
			props: {
				tabTitle: 'Warung Kopi Menu',
				linkTitle: 'Warung Kopi Bu Siti',
				linkDescription: 'Order morning coffee directly from the counter.',
				previewHost: 'warung-kopi-menu.apps.nomi.build',
				themeMode: 'system',
				accentColor: '#10b981',
				showBadge: true,
				canHideBadge: true,
				onSave,
				onUploadIcon,
			},
		});

		const browserTab = page.getByRole('tab', { name: 'Browser tab' });
		const socialTab = page.getByRole('tab', { name: 'Social media' });
		const badgeTab = page.getByRole('tab', { name: 'Built with Nomi badge' });

		const allTabs = Array.from(target.querySelectorAll('[role="tab"]')).map((el) => el.textContent?.trim());
		expect(allTabs).toEqual(['Browser tab', 'Social media', 'Built with Nomi badge']);

		const formEl = target.querySelector('.br-form') as HTMLElement;
		expect(getComputedStyle(formEl).maxWidth).toBe('none');
		expect(target.querySelector('.nv-tabs')).not.toBeNull();
		expect(target.querySelector('.br-icon-card')).not.toBeNull();

		await expect.element(browserTab).toHaveAttribute('aria-selected', 'true');
		expect(target.querySelector('[data-branding-browser-tab]')?.textContent).toContain('Warung Kopi Menu');

		const titleInput = page.getByLabelText('Tab title');
		await userEvent.clear(titleInput);
		await userEvent.type(titleInput, 'Tablet Till');
		expect(target.querySelector('[data-branding-browser-tab]')?.textContent).toContain('Tablet Till');

		await userEvent.click(socialTab);
		await expect.element(socialTab).toHaveAttribute('aria-selected', 'true');
		expect(target.querySelector('[data-branding-social-card]')?.textContent).toContain('Warung Kopi Bu Siti');
		expect(target.querySelector('[data-branding-social-card]')?.textContent).toContain('warung-kopi-menu.apps.nomi.build');
		expect(target.querySelector('.br-chat-bubble')).toBeNull();

		await userEvent.click(badgeTab);
		await expect.element(badgeTab).toHaveAttribute('aria-selected', 'true');
		expect(target.querySelector('[data-branding-badge-pill]')).not.toBeNull();
		const toggle = page.getByRole('switch', { name: /show built with nomi badge/i });
		await userEvent.click(toggle);
		expect(target.querySelector('[data-branding-badge-pill]')).toBeNull();

		await userEvent.click(page.getByRole('button', { name: 'Save branding' }));
		expect(onSave).toHaveBeenCalledTimes(1);
		expect(onSave).toHaveBeenCalledWith(
			expect.objectContaining({
				title: 'Tablet Till',
				og_title: 'Warung Kopi Bu Siti',
				show_nomi_badge: false,
			}),
		);
	});

	it('locks badge visibility toggle with upgrade prompt on free plans', async () => {
		await page.viewport(960, 800);
		const target = inRoot(840, 'dark');
		render(BrandingPanel, {
			target,
			props: {
				tabTitle: 'Warung Kopi',
				showBadge: true,
				canHideBadge: false,
				planName: 'Free',
			},
		});

		await userEvent.click(page.getByRole('tab', { name: 'Built with Nomi badge' }));
		const toggle = page.getByRole('switch', { name: /show built with nomi badge/i });
		await expect.element(toggle).toBeDisabled();
		expect(target.textContent ?? '').toMatch(/upgrade/i);
		expect(target.querySelector('[data-branding-badge-pill]')).not.toBeNull();
	});

	it('stacks cleanly at 320px mobile width without horizontal overflow', async () => {
		await page.viewport(360, 720);
		const target = inRoot(320, 'dark');
		render(BrandingPanel, {
			target,
			props: {
				tabTitle: 'Warung Kopi Bu Siti',
				linkTitle: 'Warung Kopi Bu Siti',
				linkDescription: 'Fresh iced coffee and warm snacks ready to order.',
				previewHost: 'warung-kopi-menu.apps.nomi.build',
				showBadge: true,
				canHideBadge: true,
			},
		});

		const root = target.querySelector('.br-root') as HTMLElement;
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth + 2);
		await userEvent.click(page.getByRole('tab', { name: 'Social media' }));
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth + 2);
	});
});
