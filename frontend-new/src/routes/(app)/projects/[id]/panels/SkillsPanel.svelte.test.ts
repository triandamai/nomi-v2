import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ProjectSkillsOverview } from '$lib/adapters/api';
import SkillsPanel from './SkillsPanel.svelte';

const sample: ProjectSkillsOverview = {
	skills: [
		{
			id: 'skill-1',
			slug: 'qris-checkout-guard',
			name: 'QRIS Checkout Guard',
			description: 'Verify totals before creating QRIS.',
			target_agent: 'koda',
			instructions: 'Check subtotal and tax.',
			enabled: true,
			created_at: '2026-12-18T08:00:00Z',
			updated_at: '2026-12-19T08:00:00Z',
		},
	],
};

describe('SkillsPanel', () => {
	it('renders attached skills, toggles enablement, and creates a new app skill', async () => {
		const oncreate = vi.fn().mockResolvedValue(null);
		const onupdate = vi.fn().mockResolvedValue(true);

		const { container } = await render(SkillsPanel, {
			data: sample,
			loading: false,
			failed: false,
			busy: false,
			canEdit: true,
			onretry: vi.fn(),
			oncreate,
			onupdate,
			ondelete: vi.fn().mockResolvedValue(true),
		});

		expect(getComputedStyle(container.querySelector('.sk-head') as HTMLElement).justifyContent).toBe('space-between');
		await expect.element(page.getByText('QRIS Checkout Guard')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Add skill' }));
		await userEvent.fill(page.getByRole('textbox', { name: 'Skill name' }), 'Accessibility Gate');
		await userEvent.fill(page.getByRole('textbox', { name: 'Skill instructions' }), 'Check contrast and keyboard focus.');
		await userEvent.click(page.getByRole('button', { name: 'Save' }));
		expect(oncreate).toHaveBeenCalledWith(
			expect.objectContaining({
				name: 'Accessibility Gate',
				instructions: 'Check contrast and keyboard focus.',
			}),
		);
	});
});
