import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { ProjectShowcase } from '$lib/adapters/api';
import ShowcasePanel from './ShowcasePanel.svelte';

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
});
