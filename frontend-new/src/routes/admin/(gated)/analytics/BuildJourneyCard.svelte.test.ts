import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import type { AdminJourneys } from '$lib/admin/api';
import BuildJourneyCard from './BuildJourneyCard.svelte';

const journeys: AdminJourneys = {
	projects: 12,
	stops: 3,
	cost_per_first_version_usd: 0.42,
	moments: [
		{ moment: 'first_word', reached: 12, seconds: 4 },
		{ moment: 'opened', reached: 11, seconds: 9 },
		{ moment: 'preview_running', reached: 8, seconds: 95 },
		{ moment: 'first_page', reached: 8, seconds: 240 },
		{ moment: 'first_version', reached: 7, seconds: 780 },
		{ moment: 'first_link', reached: 0, seconds: null },
	],
};

describe('the build journey in Admin', () => {
	it('shows each moment, how long it took and how many projects got there', async () => {
		render(BuildJourneyCard, { props: { journeys, language: 'en' } });
		const row = page.getByRole('row', { name: /First version ready/ });
		await expect.element(row).toHaveTextContent('13 min');
		await expect.element(row).toHaveTextContent('7 of 12');
		await expect.element(page.getByRole('row', { name: /First link/ })).toHaveTextContent('—');
	});

	it('says so when nobody built anything yet', async () => {
		render(BuildJourneyCard, { props: { journeys: { ...journeys, projects: 0 }, language: 'en' } });
		await expect.element(page.getByText('No new projects in this period yet.')).toBeVisible();
		expect(page.getByRole('table').elements()).toHaveLength(0);
	});
});
