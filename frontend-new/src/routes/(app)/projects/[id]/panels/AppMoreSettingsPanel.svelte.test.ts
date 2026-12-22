import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ProjectGeneralSettings } from '$lib/adapters/api';
import AppMoreSettingsPanel from './AppMoreSettingsPanel.svelte';

const sample: ProjectGeneralSettings = {
	id: 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',
	name: 'Restaurant Cashier',
	slug: 'restaurant-cashier',
	show_nomi_badge: true,
	can_hide_badge: false,
	analytics_mode: 'on',
	notification_prefs: {
		deploy_alerts: true,
		crew_questions: true,
		seo_audit_alerts: false,
	},
	plan_slug: 'free',
	plan_name: 'Free',
};

describe('AppMoreSettingsPanel', () => {
	it('renders General sub-nav sections, App details, Analytics privacy mode, and saves changes', async () => {
		const onsave = vi.fn().mockResolvedValue(true);
		render(AppMoreSettingsPanel, {
			data: sample,
			loading: false,
			failed: false,
			saving: false,
			canEdit: true,
			canAdmin: true,
			published: true,
			onretry: vi.fn(),
			onsave,
			onopenpermissions: vi.fn(),
			onopenexport: vi.fn(),
			onopentransfer: vi.fn(),
			onopensecrets: vi.fn(),
			onopendomain: vi.fn(),
			onopentakedown: vi.fn(),
			onopendelete: vi.fn(),
		});

		await expect.element(page.getByRole('heading', { name: 'App details' })).toBeVisible();
		await expect.element(page.getByRole('heading', { name: 'Published app' })).toBeVisible();
		await expect.element(page.getByText('GDPR friendly')).toBeVisible();

		await userEvent.click(page.getByLabelText('GDPR friendly'));
		await userEvent.click(page.getByRole('button', { name: 'Save changes' }));
		expect(onsave).toHaveBeenCalledWith(expect.objectContaining({ analytics_mode: 'gdpr' }));
	});
});
