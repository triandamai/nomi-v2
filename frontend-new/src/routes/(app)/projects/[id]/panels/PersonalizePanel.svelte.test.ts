import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ProjectPersonalizeOverview } from '$lib/adapters/api';
import PersonalizePanel from './PersonalizePanel.svelte';

const sample: ProjectPersonalizeOverview = {
	personal: { content: 'Keep replies concise.', updated_at: '2026-12-19T08:00:00Z' },
	organization: { content: 'Use IDR prices.', updated_at: '2026-12-19T08:00:00Z' },
	app: { content: 'Fast tablet checkout.', updated_at: '2026-12-20T08:00:00Z' },
	max_chars: 10000,
	can_edit_personalize: true,
	plan_slug: 'pro',
	plan_name: 'Pro',
};

describe('PersonalizePanel', () => {
	it('renders Personal, Organization, and App editors and saves updated app instructions', async () => {
		const onsave = vi.fn().mockResolvedValue(true);
		render(PersonalizePanel, {
			data: sample,
			loading: false,
			failed: false,
			savingScope: null,
			canEdit: true,
			onretry: vi.fn(),
			onsave,
		});

		await expect.element(page.getByText('Personal instructions')).toBeVisible();
		await expect.element(page.getByText('Organization instructions')).toBeVisible();
		await expect.element(page.getByText('App instructions')).toBeVisible();

		const appEditor = page.getByRole('textbox', { name: 'App instructions' });
		await userEvent.clear(appEditor);
		await userEvent.fill(appEditor, 'Always show QRIS before cash.');
		const saveBtns = page.getByRole('button', { name: 'Save changes' });
		await userEvent.click(saveBtns.nth(2));
		expect(onsave).toHaveBeenCalledWith('app', 'Always show QRIS before cash.');
	});
});
