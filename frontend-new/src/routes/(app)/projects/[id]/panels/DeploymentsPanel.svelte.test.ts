import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { m } from '$lib/paraglide/messages';
import DeploymentsPanel from './DeploymentsPanel.svelte';

const stop = () => page.getByRole('button', { name: 'Stop publish' });

describe('DeploymentsPanel', () => {
	it('shows a publish whose backend is still being made, without a stop that could not work', async () => {
		render(DeploymentsPanel, { available: true, rows: [], nextNumber: 1, running: { id: null, version: 1, elapsed: '' }, onStopPublish: vi.fn() });
		await expect.element(page.getByText(m.deploy_number({ number: 1 }))).toBeVisible();
		await expect.element(page.getByText(m.publish_preparing())).toBeVisible();
		await expect.element(stop()).not.toBeInTheDocument();
		await expect.element(page.getByText(m.deploy_none_title())).not.toBeInTheDocument();
	});

	it('stops the publish that runs', async () => {
		const onStopPublish = vi.fn();
		render(DeploymentsPanel, { available: true, rows: [], nextNumber: 2, running: { id: 'p2', version: 2, elapsed: '0:20' }, onStopPublish });
		await expect.element(page.getByText(m.projects_deploy_sheet_time())).toBeVisible();
		await stop().click();
		expect(onStopPublish).toHaveBeenCalledWith('p2');
	});

	it('shows the steps in plain words, with the one it is at', async () => {
		const { container } = await render(DeploymentsPanel, { available: true, rows: [], nextNumber: 2, running: { id: 'p2', version: 2, elapsed: '0:20', step: 'cloud_run_secrets' } });
		await expect.element(page.getByText('Preparing database')).toBeVisible();
		await expect.element(page.getByText(m.publish_step_check())).toBeVisible();
		expect(container.querySelector('[data-status="current"]')?.textContent).toContain(m.publish_step_secrets());
		expect(container.textContent).not.toContain('cloud_run');
	});

	it('names the step a publish failed at in words', async () => {
		const { container } = await render(DeploymentsPanel, { available: true, rows: [], nextNumber: 2, failure: { number: 2, step: 'cloud_run_deploy', message: 'no room', tail: [], elapsed: null, live: null } });
		await expect.element(page.getByText(m.pb_failed_first({ step: m.publish_failed_start() }))).toBeVisible();
		expect(container.textContent).not.toContain('cloud_run');
	});
});
