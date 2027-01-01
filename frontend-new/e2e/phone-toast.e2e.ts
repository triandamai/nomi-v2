import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const PROJECT = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const GOES_AFTER = 12_000;

test.setTimeout(60_000);

for (const { width, height, theme } of [
	{ width: 390, height: 844, theme: 'light' },
	{ width: 320, height: 568, theme: 'dark' },
] as const)
	test(`a refused model switch says so above the composer, offers another model, and goes (${width}px)`, async ({ page, context }) => {
		await context.addCookies([
			{ name: 'access_token', value: 'e2e-sandbox-token', url: ORIGIN },
			{ name: 'nm_theme', value: theme, url: ORIGIN },
		]);
		await page.setViewportSize({ width, height });
		await page.route('**/api/model', (route) => route.fulfill({ status: 402, json: { error: 'model_not_in_plan' } }));
		await page.goto(`/projects/${PROJECT}`);

		const composer = page.locator('[data-chat-dock]');
		const other = page.getByRole('dialog').getByRole('button', { name: /^Claude Sonnet 4\.5/ });
		await expect(async () => {
			if (!(await other.isVisible())) await composer.getByRole('button', { name: 'DeepSeek V4 Flash', exact: true }).click({ timeout: 1_000 });
			await expect(other).toBeVisible({ timeout: 1_000 });
		}).toPass();
		await other.click();

		const title = page.getByText('Couldn’t switch the model');
		await expect(title).toBeVisible();
		await expect(other).toBeHidden();
		if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/toast-${width}.png` });
		const [toast, dock] = [await page.locator('.nv-toast-card').boundingBox(), await composer.boundingBox()];
		expect(toast!.y + toast!.height).toBeLessThanOrEqual(dock!.y);
		expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
		await expect(title).toBeHidden({ timeout: GOES_AFTER });

		await composer.getByRole('button', { name: 'DeepSeek V4 Flash', exact: true }).click();
		await other.click();
		await page.getByRole('button', { name: 'Choose a model' }).click();
		await expect(other).toBeVisible();
		await expect(title).toBeHidden();
	});
