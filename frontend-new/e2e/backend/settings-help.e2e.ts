import { expect, test } from '@playwright/test';
import { createAccount, signInAgain, signInAs } from './support/accounts';
import { makePlatformAdmin } from './support/db';

async function makeAdmin() {
	const account = await createAccount();
	await makePlatformAdmin(account.email);
	return signInAgain(account);
}

test('a person asks the team, an admin replies, and the reply comes back to them', async ({ browser, page, context }) => {
	const ana = await createAccount();
	const helper = await makeAdmin();
	const question = `Aplikasiku tidak bisa dibuka ${Date.now()}`;

	await signInAs(context, ana);
	await page.goto('/settings/help', { waitUntil: 'networkidle' });
	await page.getByLabel('What’s going on?').fill(question);
	await page.getByRole('combobox', { name: 'What it’s about' }).selectOption('problem');
	await page.getByRole('button', { name: 'Send', exact: true }).click();
	await expect(page.locator('a.sr-row', { hasText: question })).toContainText('Waiting for a reply');

	const team = await browser.newContext();
	await signInAs(team, helper);
	const admin = await team.newPage();
	await admin.goto('/admin/support', { waitUntil: 'networkidle' });
	const card = admin.locator('section', { hasText: question }).last();
	await card.getByLabel('Reply').fill('Sudah kami perbaiki. Coba lagi ya.');
	await card.getByRole('button', { name: 'Send', exact: true }).click();
	await expect(admin.getByText('Reply sent')).toBeVisible();
	await team.close();

	await page.goto('/inbox', { waitUntil: 'networkidle' });
	await expect(page.getByText('The Nomi team replied').first()).toBeVisible();
	await page.goto('/settings/help', { waitUntil: 'networkidle' });
	await page.locator('a.sr-row', { hasText: question }).click();
	await expect(page.getByText('Sudah kami perbaiki. Coba lagi ya.').first()).toBeVisible();
});

test('a skill from Nomi is read, added and switched off', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await page.goto('/settings/skills', { waitUntil: 'networkidle' });
	await page.getByRole('link', { name: /^Invoices/ }).click();
	await page.getByRole('button', { name: 'Add', exact: true }).click();
	const use = page.getByRole('switch', { name: /Invoices/ });
	await expect(use).toBeChecked();
	const saved = page.waitForResponse((response) => response.request().method() === 'POST');
	await use.click();
	expect((await saved).ok()).toBe(true);
	await page.reload({ waitUntil: 'networkidle' });
	await expect(use).not.toBeChecked();
});

test('an article put in the documentation can be read by anyone', async ({ browser, page, context }) => {
	const helper = await makeAdmin();
	await signInAs(context, helper);
	const title = `Pindah domain ${Date.now()}`;
	await page.goto('/admin/support/articles/new', { waitUntil: 'networkidle' });
	await page.getByLabel('Title').fill(title);
	await page.getByLabel('Answer').fill('Buka proyekmu, lalu tekan **Domain**.');
	await page.getByRole('switch', { name: 'Show in Documentation' }).click();
	await page.getByRole('button', { name: 'Save article' }).click();
	await expect(page).toHaveURL(/\/admin\/support$/);

	const visitor = await (await browser.newContext()).newPage();
	await visitor.goto('/docs?lang=en', { waitUntil: 'networkidle' });
	await visitor.getByRole('link', { name: new RegExp(title) }).click();
	await expect(visitor.getByRole('heading', { level: 1, name: title })).toBeVisible();
	await expect(visitor.getByText('Buka proyekmu')).toBeVisible();
	await visitor.context().close();
});
