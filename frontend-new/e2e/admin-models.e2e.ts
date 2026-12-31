import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test.beforeEach(async ({ context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
});

test('an admin deletes the default model from the list after confirming', async ({ page }) => {
	await page.goto('/admin/models');
	await page.getByRole('button', { name: 'Delete DeepSeek V4.1 Flash' }).click();
	const dialog = page.getByRole('dialog', { name: 'Delete DeepSeek V4.1 Flash?' });
	await expect(dialog.getByText('The oldest model that’s on becomes the default.', { exact: false })).toBeVisible();
	await dialog.getByRole('button', { name: 'Delete model' }).click();
	await expect(dialog).toBeHidden();
});

test('embedding starts on a connected provider that makes embeddings', async ({ page }) => {
	await page.goto('/admin/models/embedding');
	await expect(page.getByRole('radio', { name: 'A connected provider' })).toHaveAttribute('aria-checked', 'true');
	await expect(page.getByLabel('Provider', { exact: true })).toHaveValue('conn-openai');
	await expect(page.getByRole('option', { name: 'DeepSeek' })).toHaveCount(0);
});
