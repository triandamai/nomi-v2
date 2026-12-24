import { randomUUID } from 'node:crypto';
import { expect, test } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { BACKEND_URL } from './support/env';
import { codeFor } from './support/mailpit';
import { fromProfile } from './support/profile';
import { menu, openSettings, popup, row } from './support/settings';

type Preferences = { theme: string; timezone: string; language: string; default_agent: string | null; enter_sends: boolean };
const preferences = async (account: Account) => (await (await api(account, '/api/preferences')).json()) as Preferences;
const login = (email: string, password: string) =>
	fetch(`${BACKEND_URL}/api/auth/login`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email, password }) });

test('settings open over the page someone is on, and closing goes back to it', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await page.goto('/inbox', { waitUntil: 'networkidle' });
	await fromProfile(page, 'link', 'Settings');
	await expect(popup(page)).toBeVisible();
	await expect(page).toHaveURL(/\/settings\//);
	await menu(page).getByRole('link', { name: 'Memory' }).click();
	await expect(popup(page).getByRole('heading', { level: 1, name: 'Memory' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(popup(page)).toHaveCount(0);
	await expect(page).toHaveURL(/\/inbox$/);
});

test('preferences save as they’re changed', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'preferences');

	await page.getByRole('radio', { name: 'Light' }).check();
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
	await expect.poll(async () => (await preferences(account)).theme).toBe('light');
	await page.getByRole('combobox', { name: 'Time zone' }).selectOption('Asia/Makassar');
	await expect.poll(async () => (await preferences(account)).timezone).toBe('Asia/Makassar');
	await page.getByRole('combobox', { name: 'New chats start with' }).selectOption({ label: 'Dana' });
	await expect.poll(async () => (await preferences(account)).default_agent).toBe('money');
	await page.getByRole('switch', { name: 'Enter sends' }).click();
	await expect.poll(async () => (await preferences(account)).enter_sends).toBe(false);

	await page.getByRole('radio', { name: 'Bahasa Indonesia' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Preferensi' })).toBeVisible();
	expect((await preferences(account)).language).toBe('id');
});

test('other devices are signed out, this one stays', async ({ page, context }) => {
	const account = await createAccount();
	for (const name of ['iPhone 15', 'Pixel 9']) {
		const id = randomUUID();
		await api(account, '/api/devices', { method: 'POST', headers: { 'x-device-id': id }, body: JSON.stringify({ device_id: id, platform: 'ios', name, app_version: '1.0.0' }) });
	}
	await signInAs(context, account);
	await openSettings(page, 'general');
	await page.getByRole('button', { name: /^Sign out .*iPhone 15/ }).click();
	await expect(page.getByText(/^Signed out .*iPhone 15/)).toBeVisible();
	await expect(row(page, 'iPhone 15')).toHaveCount(0);
	await page.getByRole('button', { name: 'Sign out others' }).click();
	await expect(page.getByText('Every other device is signed out')).toBeVisible();
	await expect(row(page, 'Pixel 9')).toHaveCount(0);
	await page.reload();
	await expect(page.getByRole('heading', { level: 1, name: 'Account' })).toBeVisible();
});

test('the password changes with the current one', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'general');
	await page.getByRole('button', { name: 'Change your password' }).click();
	const dialog = page.getByRole('dialog', { name: 'Change your password' });
	await dialog.getByLabel('Current password').fill('not-my-password');
	await dialog.getByLabel('New password', { exact: true }).fill('brand-new-horse');
	await dialog.getByLabel('Confirm new password').fill('brand-new-hors');
	await dialog.getByRole('button', { name: 'Save password' }).click();
	await expect(dialog.getByText('The two passwords don’t match.')).toBeVisible();
	await dialog.getByLabel('Confirm new password').fill('brand-new-horse');
	await dialog.getByRole('button', { name: 'Save password' }).click();
	await expect(dialog.getByText('That isn’t your current password.')).toBeVisible();
	await dialog.getByLabel('Current password').fill(account.password);
	await dialog.getByRole('button', { name: 'Save password' }).click();
	await expect(page.getByText('Password changed', { exact: true })).toBeVisible();
	await expect(dialog).toHaveCount(0);

	expect((await login(account.email, account.password)).status).toBe(401);
	expect((await login(account.email, 'brand-new-horse')).status).toBe(200);
	await page.reload();
	await expect(page).toHaveURL(/\/settings\/general$/);
});

test('the email changes with the password and a code sent to the new address', async ({ page, context }) => {
	const account = await createAccount();
	const other = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'general');
	await page.getByRole('button', { name: 'Change your email' }).click();
	const dialog = page.getByRole('dialog', { name: 'Change your email' });
	await dialog.getByLabel('New email').fill(other.email);
	await expect(dialog.getByRole('button', { name: 'Continue' })).toBeDisabled();
	await dialog.getByLabel('Current password').fill(account.password);
	await dialog.getByRole('button', { name: 'Continue' }).click();
	await expect(dialog.getByText('There’s already an account with this email.', { exact: false })).toBeVisible();

	const next = `moved-${Date.now()}@nomi.test`;
	await dialog.getByLabel('New email').fill(next);
	const started = Date.now();
	await dialog.getByRole('button', { name: 'Continue' }).click();
	const coded = page.getByRole('dialog', { name: 'Check your new email' });
	await expect(coded).toBeVisible();
	const code = await codeFor(next, /new email/i, { after: started - 1000 });
	await coded.getByRole('textbox', { name: 'Digit 1 of 6' }).click();
	await page.keyboard.type(code);
	await expect(page.getByText(`Your email is now ${next}.`, { exact: false })).toBeVisible();
	expect((await login(next, account.password)).status).toBe(200);
	expect((await login(account.email, account.password)).status).toBe(401);
});

test('deleting the account: shared workspaces first, then the password closes it', async ({ page, context }) => {
	const account = await createAccount();
	const teammate = await createAccount();
	const org = ((await (await api(account, '/api/orgs')).json()) as { orgs: { id: string; name: string }[] }).orgs[0];
	const invite = (await (await api(account, `/api/orgs/${org.id}/invites`, { method: 'POST', body: JSON.stringify({ email: teammate.email }) })).json()) as { code: string };
	expect((await api(teammate, `/api/invites/${invite.code}/accept`, { method: 'POST' })).ok).toBe(true);
	const { sub } = (await (await api(teammate, '/api/whoami')).json()) as { sub: string };

	await signInAs(context, account);
	await openSettings(page, 'general');
	await page.getByRole('button', { name: 'Delete', exact: true }).click();
	const dialog = page.getByRole('dialog', { name: 'Delete your account?' });
	await dialog.getByLabel('Current password').fill(account.password);
	await dialog.getByRole('button', { name: 'Delete account' }).click();
	await expect(dialog.getByRole('alert')).toContainText('First hand these workspaces to someone else');
	await expect(dialog.getByRole('link', { name: org.name })).toHaveAttribute('href', `/settings/workspaces/${org.id}`);

	expect((await api(account, `/api/orgs/${org.id}/members/${sub}`, { method: 'DELETE' })).ok).toBe(true);
	await dialog.getByLabel('Current password').fill('not-my-password');
	await dialog.getByRole('button', { name: 'Delete account' }).click();
	await expect(dialog.getByText('That isn’t your current password.')).toBeVisible();
	await dialog.getByLabel('Current password').fill(account.password);
	await dialog.getByRole('button', { name: 'Delete account' }).click();
	await expect(page).toHaveURL(/\/sign-in\?closed=1$/);
	expect((await login(account.email, account.password)).status).toBe(200);
});

test('the lines between sections stay after a refresh and after switching pages', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	const lines = () =>
		popup(page)
			.locator('section')
			.filter({ has: page.getByRole('heading', { level: 2 }) })
			.evaluateAll((sections) => sections.map((section) => getComputedStyle(section).borderTopWidth));
	await openSettings(page, 'notifications');
	await expect.poll(lines).toEqual(['1px', '1px', '1px', '1px']);
	await page.reload({ waitUntil: 'networkidle' });
	await expect.poll(lines).toEqual(['1px', '1px', '1px', '1px']);
	await menu(page).getByRole('link', { name: 'Crew' }).click();
	await expect.poll(lines).toEqual(['0px', '1px']);
	await menu(page).getByRole('link', { name: 'Notifications' }).click();
	await expect.poll(lines).toEqual(['1px', '1px', '1px', '1px']);
});
