import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';

test('admin product analytics renders Overview, Home, Chat, filters, sorting, and CSV export', async ({ page, context }) => {
	await context.addCookies([
		{ name: 'nm_theme', value: 'dark', url: ORIGIN },
		{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN },
	]);

	await page.goto('/admin/analytics');
	await expect(page.getByRole('heading', { level: 1, name: 'Product analytics' })).toBeVisible();
	await expect(page.locator('.an-kpi-label', { hasText: 'Active builders' })).toBeVisible();
	await expect(page.getByText('68.4%')).toBeVisible();
	await expect(page.getByText('Activation funnel')).toBeVisible();

	await expect(async () => {
		await page.getByRole('radio', { name: 'Table' }).click();
		await expect(page.getByRole('table')).toBeVisible({ timeout: 1000 });
	}).toPass();
	await page.getByRole('radio', { name: 'Chart' }).click();

	await page.getByRole('radio', { name: '7d' }).click();
	await expect(page).toHaveURL(/range=7d/);

	await page.getByRole('radio', { name: 'Mobile' }).click();
	await expect(page).toHaveURL(/viewport=mobile/);

	await page.getByRole('radio', { name: 'Home' }).click();
	await expect(page).toHaveURL(/section=home/);
	await expect(page.getByText('Composer modes')).toBeVisible();
	await expect(page.getByText('Custom crew builder')).toBeVisible();
	await expect(page.getByText('Command palette (⌘K)')).toBeVisible();

	await page.getByRole('radio', { name: 'Chat' }).click();
	await expect(page).toHaveURL(/section=chat/);
	await expect(page.getByText('Crew leaderboard')).toBeVisible();
	await expect(page.getByText('Kasir Kopi')).toBeVisible();

	const firstRowBefore = page.locator('.an-table tbody tr').first();
	await expect(firstRowBefore).toContainText('Koda');
	await page.getByRole('button', { name: 'Positive' }).click();
	await expect(page.locator('.an-table tbody tr').first()).toContainText('Kasir Kopi');

	const csvRes = await page.request.get('/admin/analytics/export?section=chat&range=7d&viewport=mobile');
	expect(csvRes.status()).toBe(200);
	expect(csvRes.headers()['content-type']).toContain('text/csv');
	expect(await csvRes.text()).toContain('chat,7d,mobile,dau,48');
});

test('admin product analytics handles empty and error states without raw error codes', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-empty', url: ORIGIN }]);
	await page.goto('/admin/analytics');
	await expect(page.getByText('No activity in this window')).toBeVisible();

	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-error', url: ORIGIN }]);
	await page.goto('/admin/analytics');
	await expect(page.getByText('Analytics couldn’t load')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
	const bodyText = await page.locator('.an-root').innerText();
	expect(bodyText).not.toMatch(/\b(400|401|403|404|429|500|502|503)\b|upstream_timeout/);
});

test('analytics events endpoint forwards batches cleanly', async ({ page, context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: ORIGIN }]);
	const res = await page.request.post('/analytics/events', {
		headers: { 'content-type': 'application/json' },
		data: JSON.stringify({
			events: [{ surface: 'home', event_name: 'home.view', viewport: 'desktop', props: { theme: 'dark' } }],
		}),
	});
	expect(res.status()).toBe(204);
});
