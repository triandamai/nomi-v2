import { expect, test } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { menu, openSettings, popup } from './support/settings';

const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==', 'base64');
const unique = () => `e2e_${Date.now().toString(36)}${Math.floor(Math.random() * 1000)}`;
type Profile = { display_name: string; username: string; avatar_url: string | null; show_crew_publicly: boolean };
const profileOf = async (account: Account) => (await (await api(account, '/api/profile')).json()) as Profile;

test('the name and username are saved, and unsaved changes are asked about', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'profile');
	const username = unique();
	await page.getByRole('textbox', { name: 'Display name' }).fill('Sari Wulandari');
	await page.getByRole('textbox', { name: 'Username' }).fill(username);
	await expect(page.getByText(`/@${username} · available`)).toBeVisible();

	await menu(page).getByRole('link', { name: 'Crew' }).click();
	const asks = page.getByRole('dialog', { name: 'Leave without saving?' });
	await asks.getByRole('button', { name: 'Keep editing' }).click();
	await popup(page).getByRole('button', { name: 'Save' }).click();
	await expect(page.getByText('Profile saved')).toBeVisible();
	await expect(menu(page).getByRole('link', { name: /Sari Wulandari/ })).toBeVisible();
	const saved = await profileOf(account);
	expect([saved.display_name, saved.username]).toEqual(['Sari Wulandari', username]);

	await page.getByRole('switch', { name: 'Show crew on profile' }).click();
	await expect.poll(async () => (await profileOf(account)).show_crew_publicly).toBe(true);
});

test('a username is checked as it’s typed', async ({ page, context }) => {
	const [other, account] = [await createAccount(), await createAccount()];
	const taken = unique();
	await api(other, '/api/profile', { method: 'PUT', body: JSON.stringify({ username: taken }) });
	await signInAs(context, account);
	await openSettings(page, 'profile');
	const field = page.getByRole('textbox', { name: 'Username' });
	await field.fill('sari-w');
	await expect(page.getByText('Letters, numbers, underscores and periods only.')).toBeVisible();
	await field.fill(taken);
	await expect(field).toHaveAttribute('aria-invalid', 'true');
	await expect(page.getByText(/taken/)).toBeVisible();
});

test('the photo is changed and removed', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'profile');
	await popup(page).locator('input[type="file"]').setInputFiles({ name: 'me.png', mimeType: 'image/png', buffer: PNG });
	await expect(page.getByText('Photo saved')).toBeVisible();
	expect((await profileOf(account)).avatar_url).toMatch(/^\/avatars\//);
	await page.getByRole('button', { name: 'Remove', exact: true }).click();
	await expect.poll(async () => (await profileOf(account)).avatar_url).toBeNull();
});
