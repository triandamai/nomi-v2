import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const KASIR = 'c1a1c2d4-0000-4000-8000-000000000001';

test('a project opens from the list onto its own logs, one tab at a time', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/projects');
	await page.getByRole('link', { name: 'Open Kasir Kopi' }).click();
	await expect(page).toHaveURL(new RegExp(`/admin/projects/${KASIR}$`));
	await expect(page.getByRole('heading', { level: 1, name: 'Kasir Kopi' })).toBeVisible();
	await expect(page.getByText('Owner sari@kopikita.id, workspace Kopi Kita')).toBeVisible();

	const sections = page.getByRole('navigation', { name: 'Project sections' });
	await expect(sections.getByRole('link', { name: 'Sandbox' })).toHaveAttribute('aria-current', 'page');
	await expect(page.getByRole('list', { name: 'Sandbox log' }).getByRole('listitem')).toHaveCount(3);

	await sections.getByRole('link', { name: 'Crew' }).click();
	await expect(page).toHaveURL(/tab=crew/);
	const turns = page.getByRole('list', { name: 'Agent turn log' });
	await expect(turns.getByRole('listitem')).toHaveCount(4);
	await page.getByRole('link', { name: 'Problems only' }).click();
	await expect(page).toHaveURL(/tab=crew.*problems=true/);
	await expect(turns.getByRole('listitem')).toHaveCount(2);

	await sections.getByRole('link', { name: 'Builds' }).click();
	await page.getByText('npm run build', { exact: true }).click();
	await expect(page.getByText('Could not resolve')).toBeVisible();

	await sections.getByRole('link', { name: 'Deployments' }).click();
	await expect(page.getByRole('list', { name: 'Deployment log' }).getByRole('listitem')).toHaveCount(1);

	await sections.getByRole('link', { name: 'Issues' }).click();
	await expect(page.getByText('Struk tidak tercetak setelah bayar')).toBeVisible();
});

test('a project that can’t be read says so and offers to try again', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-error', url: ORIGIN }]);
	await page.goto(`/admin/projects/${KASIR}`);
	await expect(page.getByText('Couldn’t load this project')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Try again' })).toBeVisible();
});
