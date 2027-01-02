import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test('admin observability opens each log, says why a turn went wrong, and narrows to problems', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/observability/turns');
	await expect(page.getByRole('heading', { level: 1, name: 'Agent turn log' })).toBeVisible();

	const nav = page.getByRole('navigation', { name: 'Admin' });
	for (const name of ['Sandbox log', 'Agent turn log', 'Build log', 'Deployment log']) await expect(nav.getByRole('link', { name })).toBeVisible();

	const log = page.getByRole('list', { name: 'Agent turn log' });
	await expect(log.getByRole('listitem')).toHaveCount(5);
	await log.getByRole('listitem').filter({ hasText: 'No answer' }).locator('summary').click();
	await expect(page.getByText('The model wrote only thinking and stopped with error after 321 output tokens.')).toBeVisible();

	await page.getByRole('link', { name: 'Problems only' }).click();
	await expect(page).toHaveURL(/problems=true/);
	await expect(log.getByRole('listitem')).toHaveCount(2);

	await page.getByRole('searchbox', { name: 'Search the log' }).fill('batik');
	await page.getByRole('button', { name: 'Search', exact: true }).click();
	await expect(page).toHaveURL(/query=batik/);
	await expect(page).toHaveURL(/problems=true/);
	await expect(log.getByRole('listitem')).toHaveCount(1);

	await nav.getByRole('link', { name: 'Build log' }).click();
	await page.getByText('npm run build', { exact: true }).click();
	await expect(page.getByText('Could not resolve')).toBeVisible();
});

test('a log that can’t be read says so and offers to try again', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-error', url: ORIGIN }]);
	await page.goto('/admin/observability/sandboxes');
	await expect(page.getByText('The log couldn’t be loaded')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Try again' })).toBeVisible();
});

test('the sandbox log lists projects, and opening one shows its own log', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/observability/sandboxes', { waitUntil: 'networkidle' });
	const projects = page.getByRole('list', { name: 'Sandbox log' });
	await expect(projects.getByRole('listitem')).toHaveCount(2);
	await expect(page.getByText('mkdir: Permission denied')).toHaveCount(0);
	await projects.getByRole('link', { name: /Kasir Kopi/ }).click();

	await expect(page).toHaveURL(/\/admin\/observability\/sandboxes\/c1a1c2d4/);
	await expect(page.getByRole('heading', { level: 1, name: 'Kasir Kopi' })).toBeVisible();
	const log = page.getByRole('list', { name: 'Kasir Kopi' });
	await expect(log.getByRole('listitem')).toHaveCount(3);
	await log.locator('summary').nth(1).click();
	await expect(log.getByText('mkdir: Permission denied').first()).toBeVisible();
	await page.getByRole('link', { name: 'Problems only' }).click();
	await expect(log.getByRole('listitem')).toHaveCount(2);
	await page.getByRole('banner').or(page.locator('header')).getByRole('link', { name: 'Sandbox log' }).first().click();
	await expect(projects).toBeVisible();
});
