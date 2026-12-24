import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { BACKEND_URL } from './support/env';
import { seedHevy, seedMemory, seedNomiModel, seedUsage } from './support/seed';

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true });

test('every settings section is its own screen, with the way back, and fits the phone', async ({ page, context }) => {
	test.slow();
	const account = await createAccount();
	await Promise.all([
		seedNomiModel(account.email),
		seedHevy(account.email),
		seedMemory(account.email, { content: 'Gym Mon, Wed, Fri at 06:30', kind: 'routine' }),
		seedUsage(account.email, { model: 'deepseek-flash', input: 3_000, output: 500 }),
	]);
	await signInAs(context, account);
	await page.goto('/settings', { waitUntil: 'networkidle' });
	const links = await page.locator('main a[href^="/settings/"], .ms-root a[href^="/settings/"]').evaluateAll((all) => [...new Set(all.map((link) => link.getAttribute('href')!))]);
	expect(links.length).toBeGreaterThan(8);
	for (const href of links) {
		await page.goto(href, { waitUntil: 'networkidle' });
		await expect(page.getByRole('heading', { level: 1 }).last(), href).toBeVisible();
		await expect(page.locator('.ssc-back'), href).toBeVisible();
		expect(await page.evaluate(() => document.documentElement.scrollWidth), href).toBeLessThanOrEqual(390);
	}
	await page.locator('.ssc-back').click();
	await expect(page).toHaveURL(/\/settings(\/workspaces)?$/);
});

test('the password and a preference change from a phone', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/settings/preferences', { waitUntil: 'networkidle' });
	await page.getByRole('switch', { name: 'Enter sends' }).click();
	await expect.poll(async () => ((await (await api(account, '/api/preferences')).json()) as { enter_sends: boolean }).enter_sends).toBe(false);

	await page.goto('/settings/general', { waitUntil: 'networkidle' });
	await page.getByRole('button', { name: 'Change your password' }).click();
	await page.getByLabel('Current password').fill(account.password);
	await page.getByLabel('New password', { exact: true }).fill('brand-new-horse');
	await page.getByLabel('Confirm new password').fill('brand-new-horse');
	await page.getByLabel('Confirm new password').press('Enter');
	await expect(page.getByText('Password changed', { exact: true })).toBeVisible();
	const login = await fetch(`${BACKEND_URL}/api/auth/login`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: account.email, password: 'brand-new-horse' }) });
	expect(login.status).toBe(200);
});
