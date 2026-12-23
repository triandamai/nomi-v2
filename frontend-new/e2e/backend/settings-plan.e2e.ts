import { readFile } from 'node:fs/promises';
import { expect, test } from '../support/test';
import { createAccount, signInAs } from './support/accounts';
import { seedUsage } from './support/seed';
import { openSettings, row } from './support/settings';

test('the plan, this month’s use by crew and model, last month, and the export', async ({ page, context }) => {
	const account = await createAccount();
	await seedUsage(account.email, { model: 'deepseek-flash', input: 3_000, output: 500, agent: 'coding' });
	await seedUsage(account.email, { model: 'gemini-flash', input: 1_000, output: 200, agent: 'money' });
	await signInAs(context, account);
	await openSettings(page, 'plan');
	await expect(page.getByRole('meter')).toHaveAttribute('aria-valuetext', /4\.7K/);
	for (const name of ['Koda', 'Dana', 'deepseek-flash', 'gemini-flash']) await expect(row(page, name)).toBeVisible();

	const download = page.waitForEvent('download');
	await page.getByRole('link', { name: /Export/ }).click();
	const csv = await readFile((await (await download).path())!, 'utf8');
	expect(csv).toContain('deepseek-flash,nomi,3500,1');

	await page.getByRole('link', { name: 'Previous month' }).click();
	await expect(page).toHaveURL(/\?month=\d{4}-\d{2}$/);
	await expect(page.getByText('deepseek-flash', { exact: true })).toHaveCount(0);
});

test('someone on the free plan sees no payments and nothing about a payment that isn’t theirs', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await page.goto('/billing?payment=00000000-0000-0000-0000-000000000000', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL(/\/settings\/plan\?payment=/);
	await expect(page.getByRole('heading', { name: 'Plan & usage', level: 1 })).toBeVisible();
	await expect(page.getByText(/Payment received|Waiting for your payment|didn’t go through|expired/)).toHaveCount(0);
	await expect(row(page, 'Renew automatically')).toHaveCount(0);
});
