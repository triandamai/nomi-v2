import { expect, test } from '../support/test';
import { createAccount, signInAs } from './support/accounts';
import { seedHevy } from './support/seed';
import { openSettings, row } from './support/settings';

test('a key or token that’s refused says why, and nothing is kept', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await openSettings(page, 'connections');
	await expect(row(page, 'Google Workspace')).toContainText('Not set up');

	await page.getByRole('button', { name: 'Add Hevy' }).click();
	const hevy = page.getByRole('dialog', { name: 'Connect Hevy' });
	await hevy.getByLabel('API key').fill('not-a-real-key');
	await hevy.getByRole('button', { name: 'Check and connect' }).click();
	await expect(hevy.getByText(/^Hevy (didn’t accept that key|couldn’t be reached)/)).toBeVisible({ timeout: 20_000 });
	await hevy.getByRole('button', { name: 'Cancel' }).click();

	await page.getByRole('button', { name: 'Add GitHub' }).click();
	const github = page.getByRole('dialog', { name: 'Connect GitHub' });
	await github.getByLabel('Personal access token').fill('ghp_notarealtoken');
	await github.getByRole('button', { name: 'Connect with token' }).click();
	await expect(github.getByText(/^GitHub (didn.t accept the token|couldn.t be reached)/)).toBeVisible({ timeout: 30_000 });
	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.getByRole('button', { name: 'Add Hevy' })).toBeVisible();
});

test('a connected app is disconnected after it asks', async ({ page, context }) => {
	const account = await createAccount();
	await seedHevy(account.email, 'budi-lifts');
	await signInAs(context, account);
	await openSettings(page, 'connections');
	await expect(row(page, 'Hevy')).toContainText('budi-lifts');
	await row(page, 'Hevy').getByRole('button', { name: 'Disconnect' }).click();
	await page.getByRole('dialog', { name: 'Disconnect Hevy' }).getByRole('button', { name: 'Disconnect' }).click();
	await expect(page.getByRole('button', { name: 'Add Hevy' })).toBeVisible();
});
