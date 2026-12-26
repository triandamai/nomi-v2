import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { AppOperations } from '$lib/admin/api';
import AppOperationsPanel from './AppOperationsPanel.svelte';

const quiet: AppOperations = {
	limits: { max_apps: 90, publishes_per_day: 50 },
	cloud_run_apps: 3,
	publishes: { running: 1, succeeded_today: 4, failed_today: 2, minutes_this_month: 77 },
	workspace_minutes_this_month: 1200,
	cleanups: [],
	databases_to_delete: [],
};
const busy: AppOperations = {
	...quiet,
	cleanups: [{ project_id: '6d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a11', apps: ['kopi-senja-1a2b'], attempts: 6, retry_at: '2026-12-26T00:00:00Z', created_at: '2026-12-24T00:00:00Z' }],
	databases_to_delete: [{ project_id: '0d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a12', resources: ['kopi-prod', 'kopi-staging'], created_at: '2026-12-24T00:00:00Z' }],
};
const show = (data: AppOperations, canManage = true) => render(AppOperationsPanel, { operations: { ok: true, data }, canManage, form: null });

describe('AppOperationsPanel', () => {
	it('shows use against the limits and today’s publishes', async () => {
		await show(quiet);
		await expect.element(page.getByText('3 of 90')).toBeVisible();
		await expect.element(page.getByText('4 succeeded, 2 failed')).toBeVisible();
		await expect.element(page.getByText('Nothing is left to clean up.')).toBeVisible();
	});

	it('names what is still online after its project was deleted', async () => {
		await show(busy);
		await expect.element(page.getByRole('cell', { name: 'kopi-senja-1a2b' })).toBeVisible();
		await expect.element(page.getByText('Failed 6 times, trying again')).toBeVisible();
	});

	it('asks before recording that databases were deleted at Sumopod', async () => {
		await show(busy);
		await expect.element(page.getByText('kopi-prod, kopi-staging').first()).toBeVisible();
		await page.getByRole('button', { name: 'Mark kopi-prod, kopi-staging as deleted' }).click();
		await expect.element(page.getByRole('dialog', { name: 'Are these databases deleted at Sumopod?' })).toBeVisible();
	});

	it('leaves recording to people who manage the configuration', async () => {
		await show(busy, false);
		await expect.element(page.getByText('kopi-prod, kopi-staging').first()).toBeVisible();
		await expect.element(page.getByRole('button', { name: /^Mark/ })).not.toBeInTheDocument();
	});
});
