import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

const SIZES = [
	{ name: 'desktop', width: 1280, height: 800, theme: 'light' },
	{ name: 'tablet', width: 820, height: 1180, theme: 'dark' },
	{ name: 'phone', width: 390, height: 844, theme: 'dark' },
	{ name: 'small-phone', width: 320, height: 568, theme: 'light' },
] as const;

for (const { name, width, height, theme } of SIZES)
	test(`an admin deletes the models a person added (${name})`, async ({ page, context }) => {
		const shot = async (step: string) => {
			if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/user-models-${step}-${name}.png`, fullPage: true });
		};
		await context.addCookies([
			{ name: 'access_token', value: 'e2e-admin-manager', url: ORIGIN },
			{ name: 'nm_theme', value: theme, url: ORIGIN },
		]);
		await page.setViewportSize({ width, height });
		await page.goto(`/admin/users/models-${name}`);
		await page.getByRole('navigation', { name: 'User sections' }).getByRole('link', { name: 'Models' }).click();
		await expect(page).toHaveURL(/tab=models/);
		await expect(page.getByText('claude-fable-5')).toBeVisible();
		expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
		await shot('list');

		for (const label of ['CommandCode', 'My key']) {
			await expect(async () => {
				await page.getByRole('row', { name: label }).getByRole('button', { name: 'Delete' }).click({ timeout: 2_000 });
				await expect(page.getByRole('heading', { name: `Delete ${label}?` })).toBeVisible({ timeout: 1_000 });
			}).toPass();
			await shot(label === 'My key' ? 'confirm-key' : 'confirm');
			await page.getByRole('dialog').or(page.getByRole('alertdialog')).getByRole('button', { name: 'Delete' }).click();
			await expect(page.getByText('Model deleted.')).toBeVisible();
			await expect(page.getByRole('row', { name: label })).toHaveCount(0);
		}
		await expect(page.getByText('No models of their own')).toBeVisible();
		await shot('empty');
	});
