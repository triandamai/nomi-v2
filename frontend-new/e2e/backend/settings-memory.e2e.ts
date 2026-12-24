import { readFile } from 'node:fs/promises';
import { expect, test } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { seedMemory } from './support/seed';
import { openSettings, row } from './support/settings';

type Memory = { content: string };
const remembered = async (account: Account) => ((await (await api(account, '/api/memory')).json()) as { memories: Memory[] }).memories.map((one) => one.content);

test('what the crew remembers is read, corrected, forgotten and exported', async ({ page, context }) => {
	const account = await createAccount();
	await seedMemory(account.email, { content: 'Short, direct answers', kind: 'preference', weight: 4 });
	await seedMemory(account.email, { content: 'Siti is my sister in Bandung', kind: 'person' });
	await seedMemory(account.email, { content: 'Gym Mon, Wed, Fri at 06:30', kind: 'routine', learnedBy: 'health' });
	await signInAs(context, account);
	await openSettings(page, 'memory');
	await expect(row(page, 'Gym Mon, Wed, Fri at 06:30')).toContainText('Raga');

	await page.getByRole('button', { name: 'Correct it: Short, direct answers' }).click();
	const dialog = page.getByRole('dialog', { name: 'Correct it' });
	await dialog.getByLabel('What Nomi should remember').fill('Short answers in Bahasa');
	await dialog.getByRole('button', { name: 'Save' }).click();
	await expect.poll(() => remembered(account)).toContain('Short answers in Bahasa');

	await page.getByRole('button', { name: 'Forget it: Siti is my sister in Bandung' }).click();
	await expect(row(page, 'Siti is my sister in Bandung')).toHaveCount(0);
	await expect.poll(() => remembered(account), { timeout: 20_000 }).not.toContain('Siti is my sister in Bandung');

	const download = page.waitForEvent('download');
	await page.getByRole('link', { name: 'Export memory' }).click();
	const exported = JSON.parse(await readFile((await (await download).path())!, 'utf8')) as { memories: Memory[] };
	expect(exported.memories.map((one) => one.content).sort()).toEqual(['Gym Mon, Wed, Fri at 06:30', 'Short answers in Bahasa']);
});

test('the profile is written, and learning can be turned off', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'memory');
	await page.getByRole('textbox', { name: 'Profile' }).fill('Ana, Jakarta. Short answers, in Bahasa.');
	await page.getByRole('button', { name: 'Save' }).click();
	await expect(page.getByText('Profile saved. The crew reads it from the next reply.')).toBeVisible();
	await expect.poll(async () => ((await (await api(account, '/api/memory/profile')).json()) as { text: string }).text).toBe('Ana, Jakarta. Short answers, in Bahasa.');

	await page.getByRole('switch', { name: 'Search past chats' }).click();
	await expect.poll(async () => ((await (await api(account, '/api/memory/settings')).json()) as { search_past_chats: boolean }).search_past_chats).toBe(false);
	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.getByRole('switch', { name: 'Search past chats' })).not.toBeChecked();
});
