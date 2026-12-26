import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import type { ProjectShowcase } from '$lib/adapters/api';
import ShowcasePanel from './ShowcasePanel.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 760, theme: 'light' | 'dark' = 'light'): HTMLElement {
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

const sampleShowcase: ProjectShowcase = {
	showcase: false,
	blurb: 'Fast coffee ordering app',
	url: 'https://kopi.apps.nomi.build',
	can_edit: true,
	remixable: false,
	name: 'Warung Kopi Bu Siti',
	subtitle: 'Fast coffee ordering app',
	category: 'Food & Beverage',
	description: 'Order fresh coffee directly from the counter.',
	screenshots: [],
	profile_url: 'nomi.build/@mario',
};

describe('ShowcasePanel', () => {
	it('renders visibility switches, metadata fields, description modes, and saves updates', async () => {
		const onSave = vi.fn(async () => true);
		render(ShowcasePanel, {
			showcase: sampleShowcase,
			onSave,
		});

		await expect.element(page.getByText(/public visibility/i)).toBeVisible();
		await expect.element(page.getByText(/remixable/i)).toBeVisible();
		await expect.element(page.getByText(/nomi\.build\/@mario/i)).toBeVisible();

		await page.getByLabelText(/subtitle/i).fill('Neighborhood iced coffee menu');
		await page.getByRole('button', { name: /^save$/i }).click();
		expect(onSave).toHaveBeenCalledWith(
			expect.objectContaining({
				name: 'Warung Kopi Bu Siti',
				subtitle: 'Neighborhood iced coffee menu',
				category: 'Food & Beverage',
			}),
		);
	});

	it('renders the description textarea flush inside the rich-text container with zero double border or inner radius seam', async () => {
		const host = inRoot(1160, 'light');
		await render(ShowcasePanel, {
			target: host,
			props: {
				showcase: sampleShowcase,
			},
		});

		const root = host.querySelector('.sc-root') as HTMLElement;
		expect(root.getBoundingClientRect().width).toBeGreaterThanOrEqual(1120);

		const editorBox = host.querySelector('.sc-editor-box') as HTMLElement;
		const textarea = editorBox?.querySelector('textarea') as HTMLTextAreaElement;
		expect(editorBox).not.toBeNull();
		expect(textarea).not.toBeNull();

		const style = getComputedStyle(textarea);
		expect(style.borderTopWidth).toBe('0px');
		expect(style.borderLeftWidth).toBe('0px');
		expect(style.borderRightWidth).toBe('0px');
		expect(style.borderBottomWidth).toBe('0px');
		expect(style.borderTopLeftRadius).toBe('0px');
		expect(style.borderTopRightRadius).toBe('0px');
	});
});
