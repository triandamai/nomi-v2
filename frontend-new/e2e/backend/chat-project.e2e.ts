import { expect, test, type Page } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';

// Flow / Chat — Open the project you asked for, against the real backend: asking for an app in a
// chat starts a project (the backend moves the request to the project's own chat and posts its
// card here). The card opens the project by itself after three seconds, which says where it came
// from and goes back; Stay here keeps the person in the chat; the top bar keeps a shortcut.

const ASK = 'Create a web app to track my habits';
const CHAT_URL = /\/chat\/[0-9a-f-]{36}$/;
const PROJECT_URL = /\/projects\/[0-9a-f-]{36}$/;

async function openChat(page: Page, id: string) {
	await page.goto(`/chat/${id}`, { waitUntil: 'networkidle' });
}

async function ask(page: Page) {
	const composer = page.getByRole('textbox', { name: 'Message' });
	await expect(async () => {
		await composer.fill(ASK);
		await expect(page.getByRole('button', { name: 'Send' })).toBeEnabled({ timeout: 1000 });
	}).toPass();
	await page.getByRole('button', { name: 'Send' }).click();
}

test('the project the person asked for opens by itself, and the way back is offered', async ({ context, page }) => {
	const account = await createAccount();
	const { session_id } = (await (await api(account, '/api/sessions', { method: 'POST' })).json()) as { session_id: string };
	await signInAs(context, account);
	await openChat(page, session_id);
	await ask(page);

	const card = page.getByRole('article', { name: ASK });
	await expect(card).toBeVisible();
	await expect(page.getByText('I started a project for this. Rena is planning it now.')).toBeVisible();
	await expect(card.getByText('web app · Rena is planning it')).toBeVisible();
	await expect(card.getByRole('status')).toContainText(/opening in [123]s/);
	await expect(page.getByRole('link', { name: `Open ${ASK}` })).toBeVisible();

	await expect(page).toHaveURL(PROJECT_URL, { timeout: 10000 });
	expect(new URL(page.url()).searchParams.has('from')).toBe(false);
	await expect(page.getByText('Opened from your chat')).toBeVisible();
	await page.getByRole('button', { name: 'Back to chat' }).click();
	await expect(page).toHaveURL(CHAT_URL, { timeout: 15000 });

	// Back in the chat the card stays, without counting down again.
	await expect(page.getByRole('article', { name: ASK })).toBeVisible();
	await expect(page.getByRole('article', { name: ASK }).getByRole('status')).toHaveCount(0);
	await page.waitForTimeout(3500);
	await expect(page).toHaveURL(CHAT_URL);
});

test('Stay here keeps the person in the chat, and the card and top bar still open the project', async ({ context, page }) => {
	const account = await createAccount();
	const { session_id } = (await (await api(account, '/api/sessions', { method: 'POST' })).json()) as { session_id: string };
	await signInAs(context, account);
	await openChat(page, session_id);
	await ask(page);

	const card = page.getByRole('article', { name: ASK });
	await card.getByRole('button', { name: 'Stay here' }).click();
	await page.waitForTimeout(3500);
	await expect(page).toHaveURL(CHAT_URL);
	await expect(card.getByRole('status')).toHaveCount(0);

	const chip = page.getByRole('link', { name: `Open ${ASK}` });
	await expect(chip).toHaveAttribute('href', PROJECT_URL);
	await card.getByRole('link', { name: 'Open project' }).click();
	await expect(page).toHaveURL(PROJECT_URL, { timeout: 15000 });
});
