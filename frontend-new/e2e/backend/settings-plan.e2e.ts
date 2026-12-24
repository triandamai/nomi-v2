import { readFile } from 'node:fs/promises';
import { expect, test } from '../support/test';
import { api, createAccount, signInAgain, signInAs } from './support/accounts';
import { makePlatformAdmin } from './support/db';
import { seedUsage } from './support/seed';
import { openSettings, row } from './support/settings';

test('the plan, this month’s use by crew and model, and the export', async ({ page, context }) => {
	const account = await createAccount();
	await seedUsage(account.email, { model: 'deepseek-flash', input: 3_000, output: 500, agent: 'coding' });
	await seedUsage(account.email, { model: 'gemini-flash', input: 1_000, output: 200, agent: 'money' });
	await signInAs(context, account);
	await openSettings(page, 'plan');
	await expect(page.getByRole('meter')).toHaveAttribute('aria-valuetext', /4\.7K/);
	for (const name of ['Koda', 'Dana', 'deepseek-flash', 'gemini-flash']) await expect(row(page, name)).toBeVisible();

	const download = page.waitForEvent('download');
	await page.getByRole('link', { name: /Export/ }).click();
	const csv = await readFile((await (await download).path())!, 'utf8');
	expect(csv).toContain('deepseek-flash,nomi,3500,1');
});

test('someone on the free plan sees no payments and nothing about a payment that isn’t theirs', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await page.goto('/billing?payment=00000000-0000-0000-0000-000000000000', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL(/\/settings\/plan\?payment=/);
	await expect(page.getByRole('heading', { name: 'Plan & usage', level: 1 })).toBeVisible();
	await expect(page.getByText(/Payment received|Waiting for your payment|didn’t go through|expired/)).toHaveCount(0);
	await expect(row(page, 'Renew automatically')).toHaveCount(0);
});

test('the plan cards say what admin set, and the length picked carries into the payment', async ({ page, context }) => {
	const owner = await createAccount();
	await makePlatformAdmin(owner.email);
	const admin = await signInAgain(owner);
	const slug = `e2e-${Math.random().toString(36).slice(2, 8)}`;
	const plan = { slug, name: `Warung ${slug}`, monthly_tokens: 1_600_000, price_idr: 249_000, price_label: 'Rp 249.000 / month', features: ['Claude Sonnet'], max_projects: 15, is_active: true, sort_order: 90 };
	const created = await api(admin, '/api/admin/plans', { method: 'POST', body: JSON.stringify(plan) });
	expect(created.ok).toBe(true);
	const { id } = (await created.json()) as { id: string };
	try {
		const account = await createAccount();
		const { checkout_available: open } = (await (await api(account, '/api/plans')).json()) as { checkout_available: boolean };
		await signInAs(context, account);
		await openSettings(page, 'plan');
		const card = page.getByRole('listitem').filter({ has: page.getByRole('heading', { name: plan.name, exact: true }) });
		for (const line of ['Rp 249.000', '1.6M tokens a month', '15 projects', 'Claude Sonnet']) await expect(card).toContainText(line);
		await page.getByRole('radio', { name: /^12 months/ }).click();
		await expect(card).toContainText('Rp 199.200');
		await expect(card).toContainText('Rp 2.390.400 for 12 months');
		const choose = card.getByRole('button', { name: `Choose ${plan.name}` });
		if (!open) return await expect(choose).toBeDisabled();
		await choose.click();
		const pay = page.getByRole('dialog', { name: plan.name });
		await expect(pay.getByRole('radio', { name: /^12 months/ })).toBeChecked();
		await expect(pay.getByRole('button', { name: /^Pay Rp/ })).toBeEnabled();
	} finally {
		await api(admin, `/api/admin/plans/${id}`, { method: 'DELETE' });
	}
});
