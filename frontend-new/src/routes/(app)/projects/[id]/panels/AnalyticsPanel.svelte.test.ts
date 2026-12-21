import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import type { ProjectAnalyticsOverview } from '$lib/adapters/api';
import AnalyticsPanel from './AnalyticsPanel.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 1200, theme: 'light' | 'dark' = 'light'): HTMLElement {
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

const sampleAnalytics: ProjectAnalyticsOverview = {
	range: '7d',
	visitors: 275,
	pageviews: 660,
	bounce_rate: 31.4,
	avg_duration_secs: 112,
	series: [
		{ timestamp: '2026-12-14T00:00:00Z', label: 'Dec 14', visitors: 20, pageviews: 48, bounce_rate: 35, avg_duration_secs: 90 },
		{ timestamp: '2026-12-21T00:00:00Z', label: 'Dec 21', visitors: 46, pageviews: 110, bounce_rate: 28, avg_duration_secs: 120 },
	],
	pages: [
		{ path: '/', views: 340, visitors: 190 },
		{ path: '/menu', views: 185, visitors: 120 },
	],
	referrers: [
		{ name: 'Direct', visitors: 115, share: 41.8 },
		{ name: 'Instagram', visitors: 85, share: 30.9 },
	],
	can_use_extended_ranges: false,
	plan_slug: 'free',
	plan_name: 'Free',
};

describe('AnalyticsPanel', () => {
	it('renders the 4 KPI selector cards, switches range, toggles chart/table, and lists pages and referrers', async () => {
		const onRangeChange = vi.fn();
		render(AnalyticsPanel, {
			analytics: sampleAnalytics,
			onRangeChange,
		});

		await expect.element(page.getByText('275')).toBeVisible();
		await expect.element(page.getByText('660')).toBeVisible();
		await expect.element(page.getByText('/menu')).toBeVisible();
		await expect.element(page.getByText('Instagram')).toBeVisible();

		await page.getByRole('button', { name: /24 hours/i }).click();
		expect(onRangeChange).toHaveBeenCalledWith('24h');

		await page.getByRole('button', { name: /table/i }).click();
		await expect.element(page.getByRole('table')).toBeVisible();
	});

	it('renders calm empty states when there is no traffic yet', async () => {
		render(AnalyticsPanel, {
			analytics: {
				...sampleAnalytics,
				visitors: 0,
				pageviews: 0,
				bounce_rate: 0,
				avg_duration_secs: 0,
				pages: [],
				referrers: [],
			},
		});
		await expect.element(page.getByText(/no data available/i).first()).toBeVisible();
	});

	it('keeps compact fixed chart height and 1:1 viewBox scaling without bloated axis text on wide screens', async () => {
		await page.viewport(1440, 900);
		const host = inRoot(1200, 'light');
		await render(AnalyticsPanel, {
			target: host,
			props: {
				analytics: sampleAnalytics,
			},
		});

		const svg = host.querySelector('.an-svg') as SVGSVGElement;
		expect(svg).not.toBeNull();
		const rect = svg.getBoundingClientRect();
		expect(rect.height).toBeLessThanOrEqual(240);
		expect(rect.height).toBeGreaterThanOrEqual(180);

		const vbParts = (svg.getAttribute('viewBox') ?? '').split(' ').map(Number);
		expect(vbParts[2]).toBeGreaterThanOrEqual(1000);
		expect(Math.abs(vbParts[2] - rect.width)).toBeLessThanOrEqual(4);

		const axisText = svg.querySelector('.an-axis-text') as SVGTextElement;
		expect(parseFloat(getComputedStyle(axisText).fontSize)).toBe(12);
	});
});
