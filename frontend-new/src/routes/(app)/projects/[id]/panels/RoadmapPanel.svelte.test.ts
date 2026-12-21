import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ProjectRoadmapOverview } from '$lib/adapters/api';
import RoadmapPanel from './RoadmapPanel.svelte';

const sample: ProjectRoadmapOverview = {
	initiatives: [
		{
			id: 'init-1',
			title: 'Restaurant Cashier App',
			status: 'in_progress',
			product_notes: 'Touch-friendly register for counter tablets.',
			engineering_notes: 'Persist orders in Postgres.',
			position: 0,
			completed_count: 2,
			total_count: 3,
			milestones: [
				{ id: 'ms-1', initiative_id: 'init-1', title: 'Menu and register', status: 'completed', position: 0, created_at: '2026-12-16T08:00:00Z', updated_at: '2026-12-18T08:00:00Z' },
				{ id: 'ms-2', initiative_id: 'init-1', title: 'Order history and receipts', status: 'completed', position: 1, created_at: '2026-12-17T08:00:00Z', updated_at: '2026-12-18T08:00:00Z' },
				{ id: 'ms-3', initiative_id: 'init-1', title: 'Sales reports', status: 'not_started', position: 2, created_at: '2026-12-18T08:00:00Z', updated_at: '2026-12-18T08:00:00Z' },
			],
			created_at: '2026-12-16T08:00:00Z',
			updated_at: '2026-12-18T08:00:00Z',
		},
	],
};

describe('RoadmapPanel', () => {
	it('renders initiatives, progress count, milestones, and opens create initiative modal', async () => {
		const oncreateinitiative = vi.fn().mockResolvedValue(null);
		const onupdatemilestone = vi.fn().mockResolvedValue(true);
		const onaskkoda = vi.fn();

		render(RoadmapPanel, {
			data: sample,
			loading: false,
			failed: false,
			busy: false,
			canEdit: true,
			onretry: vi.fn(),
			oncreateinitiative,
			onupdateinitiative: vi.fn().mockResolvedValue(true),
			ondeleteinitiative: vi.fn().mockResolvedValue(true),
			oncreatemilestone: vi.fn().mockResolvedValue(null),
			onupdatemilestone,
			ondeletemilestone: vi.fn().mockResolvedValue(true),
			onaskkoda,
		});

		await expect.element(page.getByText('2/3')).toBeVisible();
		await expect.element(page.getByText('Menu and register')).toBeVisible();
		await expect.element(page.getByText('Sales reports')).toBeVisible();

		await userEvent.click(page.getByRole('button', { name: 'New initiative' }));
		await expect.element(page.getByRole('button', { name: 'Create initiative' })).toBeVisible();
		await userEvent.fill(page.getByRole('textbox', { name: 'Initiative title' }), 'Loyalty Program');
		await userEvent.click(page.getByRole('button', { name: 'Create initiative' }));
		expect(oncreateinitiative).toHaveBeenCalledWith(expect.objectContaining({ title: 'Loyalty Program' }));
	});
});
