import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test('the production database has a card of its own, saved apart from development', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	await page.goto('/admin/configuration/sumopod', { waitUntil: 'networkidle' });
	const card = (title: string) => page.locator('form').filter({ has: page.getByRole('heading', { name: title, exact: true }) });
	const production = card('Production database');
	await expect(card('Development database').getByLabel('Production database direct address')).toHaveCount(0);
	await production.getByLabel('Production database direct address').fill('postgres://nomi:secret@db.sumopod.test:5432/postgres');

	const sent = page.waitForRequest((request) => request.method() === 'POST' && request.url().includes('/admin/configuration/sumopod'));
	await production.getByRole('button', { name: 'Save' }).click();
	const body = (await sent).postData() ?? '';
	expect(body).toContain('value_prod_direct_url');
	expect(body).not.toContain('value_dev_direct_url');
	await expect(production.getByText('Saved', { exact: false }).first()).toBeVisible();
	await expect(card('Development database').getByRole('status')).toHaveCount(0);
});
