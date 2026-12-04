import { expect, test } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';

// Settings › Notifications against the real backend (App / Settings / Notifications Efu1r; phone
// m8Dfj): each kind of notice by push, email and Inbox, with quiet defaults (a deploy that went live
// isn't emailed), switches that save as they're ticked, ones that can't be switched off, and quiet
// hours.

type Page = { groups: { key: string; types: { key: string; push: boolean; email: boolean; web: boolean }[] }[]; quiet_hours: { start: string; end: string } | null };
const settings = async (account: Account) => (await (await api(account, '/api/notifications/settings')).json()) as Page;
const type = async (account: Account, key: string) => (await settings(account)).groups.flatMap((group) => group.types).find((each) => each.key === key)!;

test('each kind of notice is set by push, email and Inbox, and saves as it’s ticked', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/settings/general', { waitUntil: 'networkidle' });
	await page.getByRole('navigation', { name: 'Settings' }).getByRole('link', { name: 'Notifications' }).click();
	await expect(page).toHaveURL(/\/settings\/notifications$/);

	// Quiet defaults: a deploy that went live is pushed and in Inbox, not emailed.
	const readyEmail = page.getByRole('checkbox', { name: 'Deploy ready by Email' });
	await expect(readyEmail).not.toBeChecked();
	await expect(page.getByRole('checkbox', { name: 'Deploy failures by Email' })).toBeChecked();
	await readyEmail.check();
	await expect.poll(async () => (await type(account, 'deploy_ready')).email).toBe(true);
	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.getByRole('checkbox', { name: 'Deploy ready by Email' })).toBeChecked();

	// Receipts always reach you by email.
	await expect(page.getByRole('checkbox', { name: 'Billing & plan by Email' })).toBeDisabled();
	await expect(page.getByRole('checkbox', { name: 'Billing & plan by Email' })).toBeChecked();

	// News and offers are opt-in; reminder pushes can be switched off.
	await page.getByRole('checkbox', { name: 'News & offers by Email' }).check();
	await expect.poll(async () => ((await (await api(account, '/api/notifications/preferences')).json()) as { email_promos: boolean }).email_promos).toBe(true);
	await page.getByRole('checkbox', { name: 'Reminders by Push' }).uncheck();
	await expect.poll(async () => ((await (await api(account, '/api/notifications/reminder-preferences')).json()) as { push_reminders: boolean }).push_reminders).toBe(false);

	// Quiet hours: on, a later night, off.
	const quiet = page.getByRole('combobox', { name: 'Quiet hours' });
	await expect(quiet).toBeDisabled();
	await page.getByRole('switch', { name: 'Quiet hours' }).click();
	await expect.poll(async () => (await settings(account)).quiet_hours).toEqual({ start: '22:00', end: '06:00' });
	await quiet.selectOption('23:00-07:00');
	await expect.poll(async () => (await settings(account)).quiet_hours).toEqual({ start: '23:00', end: '07:00' });
	await page.getByRole('switch', { name: 'Quiet hours' }).click();
	await expect.poll(async () => (await settings(account)).quiet_hours).toBeNull();
});

test.describe('on a phone', () => {
	const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
	test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true });

	test('a type opens a sheet of switches', async ({ page, context }) => {
		const account = await createAccount();
		await signInAs(context, account);
		await page.goto('/settings', { waitUntil: 'networkidle' });
		await page.getByRole('region', { name: 'Account' }).getByRole('link', { name: /Notifications/ }).click();
		await expect(page).toHaveURL(/\/settings\/notifications$/);
		await page.getByRole('button', { name: /^Deploy ready/ }).click();
		const sheet = page.getByRole('dialog', { name: 'Deploy ready' });
		await sheet.getByRole('switch', { name: /^Email/ }).click();
		await expect.poll(async () => (await type(account, 'deploy_ready')).email).toBe(true);
		await sheet.getByRole('switch', { name: /^Push/ }).click();
		await expect.poll(async () => (await type(account, 'deploy_ready')).push).toBe(false);
	});
});
