import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const PROJECT = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';

for (const { name, width, height } of [
	{ name: 'desktop', width: 1280, height: 800 },
	{ name: 'phone', width: 390, height: 844 },
])
	test(`a sandbox that never wakes stops loading and offers to start again (${name})`, async ({ page, context }) => {
		let starts = 0;
		await context.addCookies([{ name: 'access_token', value: 'e2e-sandbox-token', url: ORIGIN }]);
		await page.setViewportSize({ width, height });
		await page.clock.install();
		await page.route('**/projects/*/sandbox/status', (route) =>
			route.fulfill({ json: { runtime: 'sandbox', available: true, state: 'starting', phase: 'waking', preview_url: null, error: '503 sprite_start_failed: no room', preview_ready: true } }),
		);
		await page.route('**/projects/*/sandbox/logs*', (route) => route.fulfill({ json: { text: '', next_offset: 0 } }));
		await page.route('**/projects/*/sandbox/start', (route) => ((starts += 1), route.fulfill({ status: 204 })));
		await page.goto(`/projects/${PROJECT}`, { waitUntil: 'networkidle' });
		if (name === 'phone') {
			const preview = page.getByRole('radio', { name: 'Preview' });
			await expect(async () => {
				await preview.click();
				await expect(preview).toHaveAttribute('aria-checked', 'true', { timeout: 1_000 });
			}).toPass();
		}
		await expect(page.getByText('Continuing environment').first()).toBeVisible();
		await page.clock.fastForward(130_000);
		await expect(page.getByText('This is taking longer than usual.').first()).toBeVisible();
		await expect(page.getByText(/503|sprite_start_failed/)).toHaveCount(0);
		if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/slow-${name}.png` });
		await page.getByRole('button', { name: 'Start again' }).first().click();
		await expect(page.getByText('Continuing environment').first()).toBeVisible();
		expect(starts).toBe(1);
	});
