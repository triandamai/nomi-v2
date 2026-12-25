import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { ProjectSeoAuditOverview } from '$lib/adapters/api';
import SeoAuditPanel from './SeoAuditPanel.svelte';

const sampleOverview: ProjectSeoAuditOverview = {
	latest: {
		id: 'audit-1',
		audit_type: 'quick',
		code_version: 3,
		published_version: 2,
		performance_score: 96,
		accessibility_score: 98,
		best_practices_score: 92,
		seo_score: 84,
		checks_total: 34,
		checks_passed: 28,
		checks_warned: 5,
		checks_failed: 1,
		changes_summary: 'Initial audit',
		checks: [
			{
				id: 'home-reachability',
				title: 'Home page reachability',
				group: 'seo',
				severity: 'critical',
				status: 'pass',
				summary: 'Your published home page responds cleanly.',
				recommendation: null,
				fix_prompt: null,
			},
			{
				id: 'sitemap',
				title: 'Sitemap',
				group: 'seo',
				severity: 'medium',
				status: 'warn',
				summary: 'No sitemap.xml found in project files.',
				recommendation: 'Generate a sitemap.xml listing all public routes.',
				fix_prompt: 'Add a sitemap.xml listing all public pages.',
			},
		],
		created_at: '2026-12-21T06:00:00Z',
	},
	history: [
		{
			id: 'audit-1',
			audit_type: 'quick',
			code_version: 3,
			published_version: 2,
			performance_score: 96,
			accessibility_score: 98,
			best_practices_score: 92,
			seo_score: 84,
			checks_total: 34,
			checks_passed: 28,
			checks_warned: 5,
			checks_failed: 1,
			changes_summary: 'Initial audit',
			checks: [],
			created_at: '2026-12-21T06:00:00Z',
		},
	],
	autopilot: {
		quick_audit_enabled: true,
		standard_audit_enabled: false,
		comprehensive_audit_enabled: false,
		auto_fix_mode: 'off',
		auto_publish_fixes: false,
	},
	can_use_paid_audits: false,
	plan_slug: 'free',
	plan_name: 'Free',
};

describe('SeoAuditPanel', () => {
	it('renders the 4 score rings, metadata row, and checks, and asks Koda for a fix', async () => {
		const onAskKoda = vi.fn();
		render(SeoAuditPanel, {
			overview: sampleOverview,
			onAskKoda,
		});

		await expect.element(page.getByText('96')).toBeVisible();
		await expect.element(page.getByText('84')).toBeVisible();
		await expect.element(page.getByText('Sitemap')).toBeVisible();

		await page.getByRole('button', { name: /sitemap/i }).click();
		await page.getByRole('button', { name: /ask koda to fix/i }).click();
		expect(onAskKoda).toHaveBeenCalledWith(expect.objectContaining({ id: 'sitemap' }));
	});

	it('runs the first audit from the empty message', async () => {
		const onRunAudit = vi.fn();
		render(SeoAuditPanel, { overview: { ...sampleOverview, latest: null, history: [] }, onRunAudit });

		await page.getByRole('button', { name: 'Run audit' }).click();
		expect(onRunAudit).toHaveBeenCalledTimes(1);
	});

	it('switches between Audit history and Autopilot tabs and saves autopilot settings', async () => {
		const onSaveAutopilot = vi.fn();
		render(SeoAuditPanel, {
			overview: sampleOverview,
			onSaveAutopilot,
		});

		await page.getByRole('tab', { name: /audit history/i }).click();
		await expect.element(page.getByText('Initial audit')).toBeVisible();

		await page.getByRole('tab', { name: /autopilot/i }).click();
		await expect.element(page.getByText(/fix issues automatically/i)).toBeVisible();
		await page.getByRole('radio', { name: /critical and high issues/i }).click();
		expect(onSaveAutopilot).toHaveBeenCalledWith({ auto_fix_mode: 'critical_high' });
	});
});
