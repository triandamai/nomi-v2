import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedNomiModel } from './support/seed';
import { openSettings } from './support/settings';

test('models and keys, and a provider that can’t be reached', async ({ page, context }) => {
	const account = await createAccount();
	await seedNomiModel(account.email);
	await signInAs(context, account);
	await openSettings(page, 'models');
	const coding = page.getByRole('combobox', { name: 'Koda builds with' });
	await coding.selectOption('same_as_chat');
	type Models = { coding: { kind: string } };
	await expect.poll(async () => ((await (await api(account, '/api/llm/models')).json()) as Models).coding.kind).toBe('same_as_chat');

	await page.getByRole('link', { name: 'Connect a provider' }).click();
	const dialog = page.getByRole('dialog', { name: 'Connect a provider' });
	await dialog.getByPlaceholder('Search providers').fill('anthro');
	await dialog.getByRole('button', { name: 'Anthropic' }).click();
	await expect(page.getByRole('dialog', { name: 'Connect Anthropic' }).getByLabel('API key')).toHaveAttribute('type', 'password');
	await page.getByRole('dialog', { name: 'Connect Anthropic' }).getByRole('button', { name: 'Models' }).click();

	await dialog.getByPlaceholder('Search providers').fill('custom');
	await dialog.getByRole('button', { name: /Custom OpenAI-compatible/ }).click();
	const custom = page.getByRole('dialog', { name: 'Connect Custom OpenAI-compatible provider' });
	await custom.getByLabel('Address').fill('https://127.0.0.1:9/v1');
	await custom.getByRole('button', { name: 'Check and connect' }).click();
	await expect(custom.getByLabel('Address')).toHaveAttribute('aria-invalid', 'true', { timeout: 30_000 });
	const { connections } = (await (await api(account, '/api/llm/connections')).json()) as { connections: unknown[] };
	expect(connections).toEqual([]);
});
