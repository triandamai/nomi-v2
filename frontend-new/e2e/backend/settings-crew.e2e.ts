import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedNomiModel, seedPersonality } from './support/seed';
import { openSettings, row } from './support/settings';

test('the crew: a member, Koda’s model, and how Nomi sounds', async ({ page, context }) => {
	const account = await createAccount();
	await seedNomiModel(account.email);
	await seedPersonality(account.email, ['Friendly and chatty', 'Formal, full sentences']);
	await signInAs(context, account);
	await openSettings(page, 'crew');
	await page.locator('.sr-row').filter({ hasText: 'Koda' }).first().click();
	await expect(page).toHaveURL(/\?member=coding$/);
	await page.getByRole('combobox', { name: 'Model' }).selectOption('same_as_chat');
	type Models = { coding: { kind: string } };
	await expect.poll(async () => ((await (await api(account, '/api/llm/models')).json()) as Models).coding.kind).toBe('same_as_chat');

	await openSettings(page, 'crew?member=money');
	await expect(page.getByRole('heading', { level: 1, name: 'Dana' })).toBeVisible();
	await expect(page.getByRole('heading', { level: 2, name: 'Apps' })).toBeVisible();
	await expect(page.getByRole('heading', { level: 2, name: 'Skills' })).toBeVisible();

	await openSettings(page, 'crew?member=personality');
	await expect(row(page, 'Formal, full sentences').getByText('current')).toBeVisible();
	await row(page, 'Friendly and chatty').getByRole('button', { name: 'Restore' }).click();
	await expect(row(page, 'Friendly and chatty').getByText('current')).toBeVisible();
});
