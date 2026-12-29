import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test('admin sandboxes names each one’s provider and lists the ones made ahead', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/sandboxes');

	const projects = page.getByRole('table', { name: 'Sandboxes' });
	await expect(projects.getByRole('row').filter({ hasText: 'nomi-project-roti-pagi-0' })).toContainText('Fly.io Sprites');
	await expect(projects.getByRole('row').filter({ hasText: 'box_7f21' })).toContainText('boat.dev');

	const spares = page.getByRole('table', { name: 'Made ahead' });
	await expect(spares.getByRole('row').filter({ hasText: 'nomi-warm-2c91' })).toContainText('Ready');
	await expect(spares.getByRole('row').filter({ hasText: 'Being made' })).toContainText('Fly.io Sprites');
});

test('admin sandboxes says so when there are none', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-empty', url: ORIGIN }]);
	await page.goto('/admin/sandboxes');
	await expect(page.getByText('No sandboxes yet')).toBeVisible();
	await expect(page.getByRole('table')).toHaveCount(0);
});
