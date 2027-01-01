import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const as = (token: string) => [{ name: 'access_token', value: `e2e-admin-${token}`, url: ORIGIN }];

test('the backend published apps share shows how it stands and can be updated', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.goto('/admin/configuration/relay');
	await expect(page.getByText('Backend for published apps')).toBeVisible();
	await expect(page.getByText('https://nomi-relay-4f2kq7x9ya-et.a.run.app')).toBeVisible();
	await page.getByRole('button', { name: 'Update', exact: true }).click();
	await expect(page.getByText('making its database')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Setting up…' })).toBeDisabled();
});

test('it says what is missing, and when it cannot be checked', async ({ page, context }) => {
	await context.addCookies(as('empty'));
	await page.goto('/admin/configuration/relay');
	await expect(page.getByText('Add the Cloud SQL server under App hosting first.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Set up', exact: true })).toBeDisabled();

	await context.addCookies(as('error'));
	await page.reload();
	await expect(page.getByText('Couldn’t check how it’s doing. Try again.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
});

test('choosing Google Cloud Build as the first builder switches it on', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.goto('/admin/configuration/build-runner');
	const builds = page.getByRole('switch', { name: 'Google Cloud Build enabled' });
	await expect(builds).not.toBeChecked();
	await page.getByRole('radio', { name: 'Google Cloud Build' }).or(page.getByRole('button', { name: 'Google Cloud Build', exact: true })).first().click();
	await expect(builds).toBeChecked();
	await expect(page.getByText('Google Cloud Build → boat.dev → Shipyard').first()).toBeVisible();
});
