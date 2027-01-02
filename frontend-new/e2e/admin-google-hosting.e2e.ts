import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const as = (token: string) => [{ name: 'access_token', value: `e2e-admin-${token}`, url: ORIGIN }];

test('the backend published apps share shows how it stands and can be updated', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.goto('/admin/configuration/relay', { waitUntil: 'networkidle' });
	await expect(page.getByText('Backend for published apps')).toBeVisible();
	await expect(page.getByText('https://nomi-relay-4f2kq7x9ya-et.a.run.app')).toBeVisible();
	await page.getByRole('button', { name: 'Update', exact: true }).click();
	await expect(page.getByText('making its database')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Setting up…' })).toBeDisabled();
});

test('it says what is missing, and when it cannot be checked', async ({ page, context }) => {
	await context.addCookies(as('empty'));
	await page.goto('/admin/configuration/relay', { waitUntil: 'networkidle' });
	await expect(page.getByText('Add the Cloud SQL server under App hosting first.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Set up', exact: true })).toBeDisabled();

	await context.addCookies(as('error'));
	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.getByText('Couldn’t check how it’s doing. Try again.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
});

test('choosing Google Cloud Build as the first builder switches it on', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.goto('/admin/configuration/build-runner', { waitUntil: 'networkidle' });
	const builds = page.getByRole('switch', { name: 'Google Cloud Build enabled' });
	await expect(builds).not.toBeChecked();
	await page.getByRole('radio', { name: 'Google Cloud Build' }).or(page.getByRole('button', { name: 'Google Cloud Build', exact: true })).first().click();
	await expect(builds).toBeChecked();
	await expect(page.getByText('Google Cloud Build → boat.dev → Shipyard').first()).toBeVisible();
});

test('testing the connection lists every part a publish needs, and what is missing', async ({ page, context }) => {
	await context.addCookies(as('empty'));
	await page.goto('/admin/configuration/hosting', { waitUntil: 'networkidle' });
	await page.getByRole('button', { name: 'Test connection' }).click();
	const parts = page.getByRole('list', { name: 'What publishing needs' }).getByRole('listitem');
	await expect(parts).toHaveCount(6);
	await expect(parts.filter({ hasText: 'App backend' })).toContainText('Not ready');
	await expect(parts.filter({ hasText: 'App backend' })).toContainText('press Set up');
	await expect(parts.filter({ hasText: 'Databases' })).toContainText('Ready');

	await context.addCookies(as('token'));
	await page.reload({ waitUntil: 'networkidle' });
	await page.getByRole('button', { name: 'Test connection' }).click();
	await expect(page.getByText('Everything a publish to Google needs is ready.')).toBeVisible();
	await expect(parts.filter({ hasText: 'Not ready' })).toHaveCount(0);
});

test('one button sets Google Cloud up, after saying what it costs', async ({ page, context }) => {
	await context.addCookies(as('empty'));
	await page.goto('/admin/configuration/hosting', { waitUntil: 'networkidle' });
	const setup = page.getByRole('region', { name: 'Set up Google Cloud' });
	const start = setup.getByRole('button', { name: 'Set up Google Cloud' });
	await expect(setup.locator('[data-command=allow]')).toContainText('deployer@nomi-prod');
	await expect(start).toBeDisabled();
	await setup.getByLabel('Registry key').fill('registry-key-value');
	await start.click();
	const dialog = page.getByRole('dialog');
	await expect(dialog).toContainText('No database is made');
	await dialog.getByRole('button', { name: 'Set up Google Cloud' }).click();
	const steps = setup.getByRole('list', { name: 'Setup steps' }).getByRole('listitem');
	await expect(steps.filter({ hasText: 'Image registry' })).toContainText('Ready');
	await expect(steps.filter({ hasText: 'Databases' })).toContainText('Ready');
	await expect(steps.filter({ hasText: 'App backend' })).toContainText('Working on it');
	await expect(setup.getByText('registry-key-value')).toHaveCount(0);
});

test('a finished setup offers to take the extra rights back', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.goto('/admin/configuration/hosting', { waitUntil: 'networkidle' });
	const setup = page.getByRole('region', { name: 'Set up Google Cloud' });
	await expect(setup.locator('[data-command=revoke]')).toContainText('remove-iam-policy-binding');
	await expect(setup.locator('[data-command=allow]')).toHaveCount(0);
});

test('a setup that cannot be read can be tried again', async ({ page, context }) => {
	await context.addCookies(as('token'));
	await page.route('**/admin/configuration/google-setup', (route) => route.fulfill({ status: 500, json: { error: 'down' } }));
	await page.goto('/admin/configuration/hosting', { waitUntil: 'networkidle' });
	const setup = page.getByRole('region', { name: 'Set up Google Cloud' });
	await expect(setup.getByText('Couldn’t check how setup is doing. Try again.')).toBeVisible();
	await page.unroute('**/admin/configuration/google-setup');
	await setup.getByRole('button', { name: 'Try again' }).click();
	await expect(setup.locator('[data-command=revoke]')).toBeVisible();
});

test('the settings above follow what setup saved, so saving them keeps it', async ({ page, context }) => {
	await context.addCookies(as('token'));
	let state = 'running';
	await page.route('**/admin/configuration/google-setup', async (route) => {
		const answer = await route.fetch();
		await route.fulfill({ response: answer, json: { ...(await answer.json()), state, step: state === 'running' ? 'relay' : null } });
	});
	await page.goto('/admin/configuration/hosting', { waitUntil: 'networkidle' });
	const setup = page.getByRole('region', { name: 'Set up Google Cloud' });
	await expect(setup.getByText('Setting up')).toBeVisible();
	state = 'ready';
	await page.waitForResponse((response) => response.url().includes('__data.json') && response.ok(), { timeout: 15_000 });
	await expect(setup.locator('[data-command=revoke]')).toBeVisible();
});
