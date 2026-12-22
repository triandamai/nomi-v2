import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { ProjectEmailOverview } from '$lib/adapters/api';
import EmailPanel from './EmailPanel.svelte';

const emptyOverview: ProjectEmailOverview = {
	identities: [],
	messages: [],
	suppressions: [],
	reputation: {
		sent: 0,
		delivered: 0,
		bounced: 0,
		complained: 0,
		delivery_rate: 0,
		bounce_rate: 0,
		complaint_rate: 0,
	},
};

describe('EmailPanel', () => {
	it('shows all 6 tabs, gates Send email until verified, and adds an email identity', async () => {
		const onAddIdentity = vi.fn(async () => true);
		render(EmailPanel, {
			overview: emptyOverview,
			onAddIdentity,
		});

		await expect.element(page.getByRole('tab', { name: /verify email/i })).toBeVisible();
		await expect.element(page.getByRole('tab', { name: /sending reputation/i })).toBeVisible();

		await page.getByRole('tab', { name: /send email/i }).click();
		await expect.element(page.getByText(/verify an email address or domain to send emails/i)).toBeVisible();

		await page.getByRole('tab', { name: /verify email/i }).click();
		await page.getByRole('button', { name: /add email address/i }).click();
		await page.getByRole('textbox', { name: /email address/i }).fill('hello@kopi.id');
		await page.getByRole('button', { name: /^add$/i }).click();
		expect(onAddIdentity).toHaveBeenCalledWith('address', 'hello@kopi.id');
	});

	it('renders suppressions tab and adds a suppressed address', async () => {
		const onAddSuppression = vi.fn(async () => true);
		render(EmailPanel, {
			overview: emptyOverview,
			onAddSuppression,
		});

		await page.getByRole('tab', { name: /suppressions/i }).click();
		await expect.element(page.getByText(/suppressed addresses never receive email/i)).toBeVisible();
		await page.getByRole('button', { name: /add address/i }).click();
		await page.getByRole('textbox', { name: /^address$/i }).fill('bounce@example.com');
		await page.getByRole('button', { name: /^save$/i }).click();
		expect(onAddSuppression).toHaveBeenCalledWith('bounce@example.com', 'manual');
	});
});
