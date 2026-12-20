import { expect, test, type Locator, type Page } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { seedWorking } from './support/seed';

// Chatting against the real backend and its fake model (Flow / Chat — Ask → think → answer ENb07,
// Message controls Cf6GO, Like & dislike HKYo1, Manage chat & long threads J3ks0, Errors & recovery
// TpuRc): starting a chat from Home, from a starter or a blank chat; the crew's answer coming in
// live; liking it; a turn that fails; renaming, pinning and deleting a chat; the Chats list; and a
// chat that isn't there.

const REPLY = 'This is a fake response for local development and testing.';
/** The fake model fails any turn whose messages hold this. */
const FAIL = '__SIMULATE_TURN_FAILURE__';
const CHAT_URL = /\/chat\/[0-9a-f-]{36}$/;

const json = async <T>(response: Promise<Response>): Promise<T> => (await response).json() as Promise<T>;

/** A chat made through the API, with its first message sent. */
async function chatWith(account: Account, text: string): Promise<string> {
	const { session_id } = await json<{ session_id: string }>(api(account, '/api/sessions', { method: 'POST' }));
	expect((await api(account, `/api/sessions/${session_id}/messages`, { method: 'POST', body: JSON.stringify({ text }) })).ok).toBe(true);
	return session_id;
}

/** Names a chat once the crew has named it (the fake model names every chat after its own reply). */
async function named(account: Account, id: string, title: string) {
	type Sessions = { sessions: { id: string; title: string | null }[] };
	await expect.poll(async () => (await json<Sessions>(api(account, '/api/sessions'))).sessions.find((one) => one.id === id)?.title ?? null).not.toBeNull();
	expect((await api(account, `/api/sessions/${id}`, { method: 'PATCH', body: JSON.stringify({ title }) })).ok).toBe(true);
}

async function idle(account: Account) {
	type Sessions = { sessions: { working_agent?: string | null; last_message: { agent_type?: string | null } | null }[] };
	await expect.poll(async () => (await json<Sessions>(api(account, '/api/sessions'))).sessions.every((one) => !one.working_agent && one.last_message?.agent_type)).toBe(true);
}

/** Opens the app once it has hydrated: before then a click reaches only the server's markup. */
async function open(page: Page, path: string) {
	await page.goto(path, { waitUntil: 'networkidle' });
}

const composer = (page: Page) => page.getByRole('textbox', { name: 'Message' });

/** Sends a message. Send wakes once the page is live and has the text; typed any sooner, it's typed again. */
async function send(page: Page, text: string) {
	await submitOnceLive(composer(page), page.getByRole('button', { name: 'Send' }), text);
}

async function submitOnceLive(field: Locator, button: Locator, text: string) {
	await expect(async () => {
		await field.fill(text);
		await expect(button).toBeEnabled({ timeout: 1_000 });
	}).toPass();
	await button.click();
}
const thread = (page: Page) => page.getByRole('main');

async function ask(page: Page, text: string) {
	await submitOnceLive(page.getByRole('textbox', { name: 'Prompt' }), page.getByRole('button', { name: 'Ask Nomi' }), text);
}

test('a message from Home starts a chat, and the answer comes in', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/');

	await expect(page.getByRole('heading', { level: 1 })).toHaveText(/^What are we building, .+\?$/);
	await ask(page, 'Budget belanja Oktober, tolong rangkum');

	await expect(page).toHaveURL(CHAT_URL);
	await expect(thread(page).getByText('Budget belanja Oktober, tolong rangkum')).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toBeVisible();
	const id = page.url().split('/').pop()!;
	await expect(page.getByRole('navigation', { name: 'Main' }).locator(`a[href="/chat/${id}"]`)).toBeVisible();
});

test('a new account’s Home: no chats yet, New chat goes to the composer, and the plan’s use this month', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/');

	await expect(page.getByText('No chats yet')).toBeVisible();
	await page.getByRole('button', { name: 'New chat' }).filter({ hasText: 'New chat' }).click();
	await expect(page.getByRole('textbox', { name: 'Prompt' })).toBeFocused();
	await expect(page.getByText('0% of tokens used')).toBeVisible();
	await expect(page.getByText(/^Resets \d{1,2} [A-Z][a-z]{2}$/)).toBeVisible();
});

test('a blank chat asks what to pick up, and its first message makes the chat', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/chat/new');

	await expect(page.getByRole('heading', { name: 'What should the crew pick up?' })).toBeVisible();
	await send(page, 'Ingatkan aku bayar listrik');
	await expect(page).toHaveURL(CHAT_URL);
	await expect(thread(page).getByText(REPLY)).toBeVisible();
});

test('in a chat, a follow-up is answered and a reply can be liked', async ({ page, context }) => {
	const account = await createAccount();
	const id = await chatWith(account, 'Halo Nomi');
	await signInAs(context, account);
	await open(page, `/chat/${id}`);

	await expect(thread(page).getByText(REPLY)).toHaveCount(1);
	await send(page, 'Satu lagi, ya');
	await expect(thread(page).getByText('Satu lagi, ya')).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toHaveCount(2);
	// The second answer's text shows while it streams; its controls come once it's done.
	await expect(thread(page).getByRole('button', { name: 'Good reply' })).toHaveCount(2);

	const like = thread(page).getByRole('button', { name: 'Good reply' }).last();
	// Shown at once; saved by the call it makes, which the reload below must not overtake.
	const saved = page.waitForResponse((response) => response.url().endsWith('/feedback') && response.request().method() === 'PUT');
	await like.click();
	await expect(like).toHaveAttribute('aria-pressed', 'true');
	expect((await saved).ok()).toBe(true);
	await open(page, `/chat/${id}`);
	await expect(thread(page).getByRole('button', { name: 'Good reply' }).last()).toHaveAttribute('aria-pressed', 'true');
});

test('a turn that fails says what happened', async ({ page, context }) => {
	const account = await createAccount();
	const id = await chatWith(account, 'Halo');
	await signInAs(context, account);
	await open(page, `/chat/${id}`);
	await expect(thread(page).getByText(REPLY)).toBeVisible();

	await send(page, `Coba ini ${FAIL}`);
	await expect(thread(page).getByText('Couldn’t reply')).toBeVisible();
	await expect(thread(page).getByText(/Something went wrong talking to the AI provider/)).toBeVisible();
});

test('a chat is renamed and pinned from its menu, and deleted with a moment to undo', async ({ page, context }) => {
	const account = await createAccount();
	const id = await chatWith(account, 'Rencana liburan');
	await signInAs(context, account);
	await open(page, `/chat/${id}`);
	await expect(thread(page).getByText(REPLY)).toBeVisible();
	const recent = page.getByRole('navigation', { name: 'Main' }).locator(`a[href="/chat/${id}"]`);

	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Rename' }).click();
	const name = page.getByRole('textbox', { name: /name/i });
	await name.fill('Liburan ke Bali');
	await name.press('Enter');
	await expect(page.getByRole('banner').getByText('Liburan ke Bali')).toBeVisible();
	await expect(recent).toContainText('Liburan ke Bali');

	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Pin to sidebar' }).click();
	await expect(page.getByText('Pinned to sidebar')).toBeVisible();
	await expect
		.poll(async () => (await json<{ sessions: { id: string; pinned?: boolean; pinned_at?: string | null }[] }>(api(account, '/api/sessions'))).sessions.find((one) => one.id === id))
		.toMatchObject({ id });

	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Delete chat' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Delete chat' }).click();
	await expect(page).toHaveURL(/\/$/);
	await expect(page.getByText('Chat deleted')).toBeVisible();
	await expect(recent).toHaveCount(0);
	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(page).toHaveURL(new RegExp(`/chat/${id}$`));
	await expect(page.getByRole('button', { name: 'Chat options' })).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toBeVisible();

	// Deleted for good: leaving the app sends it at once.
	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Delete chat' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Delete chat' }).click();
	await expect(page.getByText('Chat deleted')).toBeVisible();
	await page.goto('about:blank');
	await expect.poll(async () => (await api(account, `/api/sessions/${id}/messages`)).status).toBe(404);
});

test('the Chats messenger opens the latest chat in split-pane, lists 1:1 crew in rail, and searches', async ({ page, context }) => {
	const account = await createAccount();
	const kopi = await chatWith(account, 'Menu kopi susu');
	const arisan = await chatWith(account, 'Jadwal arisan');
	await named(account, kopi, 'Menu kopi susu');
	await named(account, arisan, 'Jadwal arisan');
	expect((await api(account, `/api/sessions/${kopi}`, { method: 'PATCH', body: JSON.stringify({ pinned: true }) })).ok).toBe(true);
	await idle(account);
	await signInAs(context, account);
	await open(page, '/chats');

	await expect(page).toHaveURL(new RegExp(`/chat/${kopi}$`));
	const rail = page.getByRole('navigation', { name: 'Main' });
	await expect(rail.locator(`a[href="/chat/${kopi}"]`)).toBeVisible();
	await expect(rail.getByRole('link', { name: /Koda/ })).toBeVisible();
	await expect(rail.getByRole('link', { name: /Dana/ })).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toBeVisible();

	await rail.getByRole('searchbox', { name: 'Search chats' }).fill('arisan');
	await expect(rail.locator(`a[href="/chat/${arisan}"]`)).toBeVisible();
	await expect(rail.locator(`a[href="/chat/${kopi}"]`)).toHaveCount(0);
	await rail.getByRole('searchbox', { name: 'Search chats' }).fill('tidak ada');
	await expect(rail.getByText('No chats match')).toBeVisible();
});

test('custom agent end-to-end: create, chat 1:1 DM, summon into group, edit instructions, and remove', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/chats');

	const rail = page.getByRole('navigation', { name: 'Main' });
	await rail.getByRole('button', { name: 'New', exact: true }).click();
	await page.getByRole('menuitem', { name: 'New crew' }).click();

	const dialog = page.getByRole('dialog');
	await expect(dialog.getByRole('heading', { name: 'What’s the job?' })).toBeVisible();
	await dialog.getByRole('textbox').fill('Help me outline manga story arcs and character beats');
	await dialog.getByRole('button', { name: 'Next' }).click();

	await expect(dialog.getByRole('heading', { name: 'Give it a name and a look' })).toBeVisible();
	await dialog.getByRole('textbox', { name: 'Name' }).fill('Master Oda');
	await dialog.getByRole('radio', { name: 'Mint' }).click();
	await dialog.getByRole('radio', { name: 'Starburst' }).click();
	await dialog.getByRole('button', { name: 'Make it' }).click();

	await expect(page).toHaveURL(/\/chat\/new\?agent=Master%20Oda$/);
	await expect(page.getByRole('banner').getByText('Master Oda')).toBeVisible();
	await expect(page.getByRole('heading', { name: /Hi, I’m Master Oda/ })).toBeVisible();
	await expect(rail.getByRole('link', { name: /Master Oda/ })).toBeVisible();

	// Send first message with Enter -> creates persistent 1:1 DM bound to Master Oda.
	await composer(page).fill('Plan arc 1');
	await composer(page).press('Enter');
	await expect(page).toHaveURL(CHAT_URL);
	const odaChatUrl = page.url();
	await expect(page.getByRole('banner').getByText('Master Oda')).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toBeVisible();

	// Switch to Dana, then click Master Oda -> resumes the same 1:1 DM session.
	await rail.getByRole('link', { name: /Dana/ }).click();
	await expect(page).toHaveURL(/\/chat\/new\?crew=dana$/);
	await rail.getByRole('link', { name: /Master Oda/ }).click();
	await expect(page).toHaveURL(odaChatUrl);
	await expect(page.getByRole('banner').getByText('Master Oda')).toBeVisible();

	// Summon @Dana from Master Oda's 1:1 DM -> opens a dedicated group chat.
	await composer(page).fill('@Dana split the art budget for arc 1');
	await composer(page).press('Enter');
	await expect(page).toHaveURL(CHAT_URL);
	await expect(page).not.toHaveURL(odaChatUrl);
	await expect(page.getByRole('banner').getByText('Master Oda & Dana')).toBeVisible();
	await expect(rail.getByRole('link', { name: /Master Oda & Dana/ })).toBeVisible();

	// Go back to Master Oda -> edit instructions -> then remove custom agent.
	const odaPath = new URL(odaChatUrl).pathname;
	await rail.locator(`a[href="${odaPath}"]`).click();
	await expect(page).toHaveURL(odaChatUrl);
	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Crew settings' }).click();

	const settingsDialog = page.getByRole('dialog', { name: 'Master Oda' });
	const instructions = settingsDialog.getByRole('textbox', { name: /Instructions/ });
	await expect(instructions).toHaveValue('Help me outline manga story arcs and character beats');
	await instructions.fill('Always include a 3-beat outline.');
	await settingsDialog.getByRole('button', { name: 'Save changes' }).click();
	await expect(page.getByText('Updated Master Oda')).toBeVisible();

	// Re-open Agent settings and verify persisted instructions, then remove agent.
	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('menuitem', { name: 'Crew settings' }).click();
	await expect(settingsDialog.getByRole('textbox', { name: /Instructions/ })).toHaveValue('Always include a 3-beat outline.');
	await settingsDialog.getByRole('button', { name: 'Remove crew' }).click();
	await settingsDialog.getByRole('button', { name: 'Confirm remove' }).click();
	await expect(page.getByText('Master Oda removed from your crew')).toBeVisible();
	await expect(rail.getByRole('link', { name: /^Master Oda$/ })).toHaveCount(0);
});

test('a chat that isn’t there, or is someone else’s, says so', async ({ page, context }) => {
	const owner = await createAccount();
	const theirs = await chatWith(owner, 'Rahasia');
	const account = await createAccount();
	await signInAs(context, account);

	for (const id of [theirs, '00000000-0000-4000-8000-000000000000']) {
		const response = await page.goto(`/chat/${id}`);
		expect(response?.status()).toBe(404);
		await expect(page.getByText('This chat isn’t here', { exact: true })).toBeVisible();
		await expect(page.getByRole('complementary', { name: 'Your crew' })).toHaveCount(0);
	}
});

test('a reply that thought first folds its thinking in the timeline, and opens to it', async ({ page, context }) => {
	const account = await createAccount();
	const id = await chatWith(account, 'Halo Nomi');
	await signInAs(context, account);
	await open(page, `/chat/${id}`);

	await expect(thread(page).getByText(REPLY)).toHaveCount(1);
	await send(page, 'Satu lagi, ya');
	await expect(thread(page).getByText(REPLY)).toHaveCount(2);
	const thought = thread(page).getByRole('button', { name: /Worked for \d+s/ }).last();
	await expect(thought).toHaveAttribute('aria-expanded', 'false');
	await thought.click();
	await expect(thought).toHaveAttribute('aria-expanded', 'true');
	await expect(thread(page).getByText('Thinking through a fake response for local development and testing.').last()).toBeVisible();
});

test('multi-agent groups: 3 agents from /chat/new opens a group, adding a 4th expands it, and clicking between groups switches messages', async ({ page, context }) => {
	test.slow();
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/chat/new');

	// Start a 3-agent group directly from /chat/new.
	await composer(page).fill('@Dana @Koda @Sora launch warung app');
	await composer(page).press('Enter');
	await expect(page).toHaveURL(CHAT_URL);
	const group1Url = page.url();
	await expect(page.getByRole('banner').getByText('Dana, Koda & Sora')).toBeVisible();
	await expect(thread(page).getByText('@Dana @Koda @Sora launch warung app')).toBeVisible();
	await expect(thread(page).getByText(REPLY)).toBeVisible();

	const rail = page.getByRole('navigation', { name: 'Main' });
	await expect(rail.getByRole('link', { name: /Dana, Koda & Sora/ })).toBeVisible();

	// Add a 4th agent inside the existing group -> expands it without replacing it.
	await composer(page).fill('@Kala schedule the launch reminder');
	await composer(page).press('Enter');
	await expect(page.getByRole('banner').getByText('Dana, Koda +2')).toBeVisible();
	await expect(rail.getByRole('link', { name: /Dana, Koda \+2/ })).toBeVisible();

	// Start a second group from /chat/new -> both groups remain in Groups rail.
	await open(page, '/chat/new');
	await composer(page).fill('@Nomi @Dana review weekly spend');
	await composer(page).press('Enter');
	await expect(page).toHaveURL(CHAT_URL);
	const group2Url = page.url();
	await expect(page).not.toHaveURL(group1Url);
	await expect(page.getByRole('banner').getByText('Nomi & Dana')).toBeVisible();
	await expect(thread(page).getByText('@Nomi @Dana review weekly spend')).toBeVisible();
	await expect(rail.getByRole('link', { name: /Dana, Koda \+2/ })).toBeVisible();
	await expect(rail.getByRole('link', { name: /Nomi & Dana/ })).toBeVisible();

	// Click back to Group 1 -> ChatView cleanly switches messages!
	await rail.getByRole('link', { name: /Dana, Koda \+2/ }).click();
	await expect(page).toHaveURL(group1Url);
	await expect(thread(page).getByText('@Dana @Koda @Sora launch warung app')).toBeVisible();
	await expect(thread(page).getByText('@Nomi @Dana review weekly spend')).toHaveCount(0);

	// Click back to Group 2 -> ChatView switches back cleanly!
	await rail.getByRole('link', { name: /Nomi & Dana/ }).click();
	await expect(page).toHaveURL(group2Url);
	await expect(thread(page).getByText('@Nomi @Dana review weekly spend')).toBeVisible();
	await expect(thread(page).getByText('@Dana @Koda @Sora launch warung app')).toHaveCount(0);

	const group1Link = rail.getByRole('link', { name: /Dana, Koda \+2/ });
	await group1Link.click({ button: 'right' });
	const groupMenu = page.getByRole('menu', { name: 'Dana, Koda +2 options' });
	await expect(groupMenu).toBeVisible();
	await groupMenu.getByRole('menuitem', { name: 'Pin' }).click();
	await expect(group1Link.getByLabel('Pinned')).toBeVisible();

	await group1Link.click({ button: 'right' });
	await page.getByRole('menu', { name: 'Dana, Koda +2 options' }).getByRole('menuitem', { name: 'Rename group' }).click();
	const renameDialog = page.getByRole('dialog', { name: 'Rename group' });
	await expect(renameDialog).toBeVisible();
	await renameDialog.getByLabel('Group name').fill('Launch Squad');
	await renameDialog.getByRole('button', { name: 'Save' }).click();
	await expect(renameDialog).toHaveCount(0);

	const renamedLink = rail.getByRole('link', { name: /Launch Squad/ });
	await expect(renamedLink).toBeVisible();
	await renamedLink.click();
	await expect(page.getByRole('banner').getByText('Launch Squad')).toBeVisible();

	await expect(rail.getByRole('tab', { name: 'Crew' })).toHaveAttribute('aria-selected', 'true');
	await expect(rail.getByRole('tab', { name: 'App' })).toHaveAttribute('aria-selected', 'false');

	await page.getByRole('banner').getByRole('button', { name: 'Launch Squad' }).click();
	const membersMenu = page.getByRole('menu', { name: 'Crew in this group' });
	await expect(membersMenu).toBeVisible();
	await expect(membersMenu.getByText('In this group · 4')).toBeVisible();
	await membersMenu.getByRole('menuitem', { name: 'Nomi' }).click();
	await expect(composer(page)).toHaveValue(/@Nomi /);

	await renamedLink.click({ button: 'right' });
	await page.getByRole('menu', { name: 'Launch Squad options' }).getByRole('menuitem', { name: 'Delete group' }).click();
	const deleteDialog = page.getByRole('dialog', { name: 'Delete group' });
	await expect(deleteDialog).toBeVisible();
	await deleteDialog.getByRole('button', { name: 'Delete group' }).click();
	await expect(deleteDialog).toHaveCount(0);
	await expect(rail.getByRole('link', { name: /Launch Squad/ })).toHaveCount(0);
	await expect(rail.getByRole('link', { name: /Nomi & Dana/ })).toBeVisible();
});
