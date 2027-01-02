import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test('an admin gives a plan its own model for each job, and it stays', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/plans/pro', { waitUntil: 'networkidle' });
	const chat = page.getByLabel('Chats start on');
	await expect(chat).toHaveValue('');
	await expect(chat.getByRole('option').first()).toHaveText('Default: DeepSeek V4.1 Flash');
	await expect(chat.getByRole('option', { name: 'GPT-4o' })).toHaveCount(0);

	await chat.selectOption({ label: 'GPT-5 mini' });
	await page.getByLabel('Makes pictures').selectOption({ label: 'Nano Banana 2.1' });
	await page.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(page.getByText('Plan saved')).toBeVisible();

	await page.reload({ waitUntil: 'networkidle' });
	await expect(chat).toHaveValue('m-gpt');
	await expect(page.getByLabel('Makes pictures')).toHaveValue('google/gemini-nano-banana-2.1');
	await expect(page.getByLabel('Builds projects')).toHaveValue('');
});
