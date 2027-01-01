import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const PROJECT = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const LOADS = 12_000;
const asleep = { runtime: 'sandbox', available: true, preview_url: null, error: null, preview_ready: true };

const SIZES = [
	{ name: 'desktop', width: 1280, height: 800, theme: 'light' },
	{ name: 'tablet', width: 820, height: 1180, theme: 'dark' },
	{ name: 'phone', width: 390, height: 844, theme: 'dark' },
	{ name: 'small-phone', width: 320, height: 568, theme: 'light' },
] as const;

const OPENED = [
	{ from: 'none', phase: 'idle', next: 'creating', says: 'Creating environment' },
	{ from: 'stopped', phase: 'stopped', next: 'starting', says: 'Continuing environment' },
] as const;

for (const { name, width, height, theme } of SIZES)
	for (const { from, phase, next, says } of OPENED)
		test(`opening a project wakes its sandbox and says so (${says}, ${name})`, async ({ page, context }) => {
			let started = false;
			const browserRuns: string[] = [];
			page.on('request', (request) => /webcontainer|\/device\//.test(request.url()) && browserRuns.push(request.url()));
			await context.addCookies([
				{ name: 'access_token', value: 'e2e-sandbox-token', url: ORIGIN },
				{ name: 'nm_theme', value: theme, url: ORIGIN },
			]);
			await page.setViewportSize({ width, height });
			await page.route('**/projects/*/sandbox/status', (route) => route.fulfill({ json: { ...asleep, state: started ? next : from, phase: started ? 'waking' : phase } }));
			await page.route('**/projects/*/sandbox/logs*', (route) => route.fulfill({ json: { text: '', next_offset: 0 } }));
			await page.route('**/projects/*/sandbox/start', (route) => ((started = true), route.fulfill({ status: 204 })));
			await page.goto(`/projects/${PROJECT}?run=device`);
			await expect.poll(() => started, { timeout: LOADS }).toBe(true);
			if (width < 768) {
				const preview = page.getByRole('radio', { name: 'Preview' });
				await expect(async () => {
					await preview.click();
					await expect(preview).toHaveAttribute('aria-checked', 'true', { timeout: 1_000 });
				}).toPass();
			}
			await expect(page.getByRole('status').getByText(says, { exact: true }).or(page.getByText(says, { exact: true })).first()).toBeVisible();
			expect(await page.evaluate(() => crossOriginIsolated)).toBe(false);
			expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
			expect(browserRuns).toEqual([]);
			if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/${from}-${name}.png` });
		});
