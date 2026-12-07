import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';

// The phone's own screens against the real backend (Flow / Mobile Chat — Start & answer): the tab
// bar in place of the drawer, Chats with its large title, rows, sheet and floating New chat.

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true });

/** A chat with a message in it, named once the crew has named it (the fake model names each chat). */
async function startChat(account: Parameters<typeof api>[0], text: string): Promise<string> {
	const { session_id } = (await (await api(account, '/api/sessions', { method: 'POST' })).json()) as { session_id: string };
	expect((await api(account, `/api/sessions/${session_id}/messages`, { method: 'POST', body: JSON.stringify({ text }) })).ok).toBe(true);
	type Sessions = { sessions: { id: string; title: string | null }[] };
	await expect
		.poll(async () => ((await (await api(account, '/api/sessions')).json()) as Sessions).sessions.find((one) => one.id === session_id)?.title ?? null)
		.not.toBeNull();
	expect((await api(account, `/api/sessions/${session_id}`, { method: 'PATCH', body: JSON.stringify({ title: text }) })).ok).toBe(true);
	return session_id;
}

test('a phone has the tab bar, and Chats as the pen draws it: large title, rows, sheet, New chat', async ({ page, context }) => {
	const account = await createAccount();
	const kopi = await startChat(account, 'Menu kopi susu');
	await startChat(account, 'Jadwal arisan');
	await signInAs(context, account);

	await page.goto('/chats', { waitUntil: 'networkidle' });
	const tabs = page.getByRole('navigation', { name: 'Main' });
	await expect(tabs.getByRole('link', { name: 'Chats' })).toHaveAttribute('aria-current', 'page');
	await expect(tabs.getByRole('link')).toHaveText(['Home', 'Chats', 'Projects', 'Inbox', 'You']);
	await expect(page.getByRole('button', { name: 'Open navigation' })).toHaveCount(0);
	await expect(page.getByRole('heading', { level: 1, name: 'Chats' })).toBeVisible();
	await expect(page.getByRole('link', { name: /Menu kopi susu/ })).toBeVisible();

	// The search narrows the list.
	await page.getByRole('searchbox', { name: 'Search chats' }).fill('arisan');
	await expect(page.getByRole('link', { name: /Menu kopi susu/ })).toHaveCount(0);
	await page.getByRole('searchbox', { name: 'Search chats' }).fill('');

	// A long press opens the chat's sheet; Pin to top pins it.
	const row = page.getByRole('link', { name: /Menu kopi susu/ });
	const box = (await row.boundingBox())!;
	await page.mouse.move(box.x + 60, box.y + box.height / 2);
	await page.mouse.down();
	await page.waitForTimeout(650);
	await page.mouse.up();
	const sheet = page.getByRole('dialog', { name: 'Menu kopi susu' });
	await expect(sheet).toBeVisible();
	await expect(page).toHaveURL(/\/chats$/);
	await sheet.getByRole('button', { name: 'Pin to top' }).click();
	await expect(sheet).toHaveCount(0);
	type Sessions = { sessions: { id: string; pinned: boolean }[] };
	await expect.poll(async () => ((await (await api(account, '/api/sessions')).json()) as Sessions).sessions.find((one) => one.id === kopi)?.pinned).toBe(true);

	// New chat floats above the tab bar.
	await page.getByRole('link', { name: 'New chat' }).click();
	await expect(page).toHaveURL(/\/chat\/new$/);

	// The other tabs go where they say; You is Settings' own index (phone-tabs.e2e.ts has the rest).
	await page.goto('/inbox', { waitUntil: 'networkidle' });
	await expect(page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Inbox' })).toHaveAttribute('aria-current', 'page');
	await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'You' }).click();
	await expect(page).toHaveURL(/\/settings$/);
});

test('You holds the settings pages and Log out: a page opened from it goes back to it', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);

	await page.goto('/settings/profile', { waitUntil: 'networkidle' });
	await expect(page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'You' })).toHaveAttribute('aria-current', 'page');
	// No drawer: You is the way to the rest of Settings.
	await expect(page.getByRole('button', { name: 'Open navigation' })).toHaveCount(0);
	// Profile is its own phone screen: its back bar names You.
	await page.getByRole('main').getByRole('link', { name: 'You' }).click();
	await expect(page).toHaveURL(/\/settings$/);
	await page.getByRole('region', { name: 'Account' }).getByRole('link', { name: /General/ }).click();
	await expect(page).toHaveURL(/\/settings\/general$/);

	// General is its own phone screen: its back bar names You.
	await page.getByRole('main').getByRole('link', { name: 'You' }).click();
	await page.getByRole('button', { name: 'Log out' }).click();
	await expect(page).toHaveURL(/\/sign-in$/);
	expect((await context.cookies()).map((cookie) => cookie.name)).not.toContain('refresh_token');
});

test.describe('on a desktop', () => {
	test.use({ viewport: { width: 1512, height: 862 }, userAgent: undefined, hasTouch: false });
	test('there is no tab bar, and Chats is the desktop list', async ({ page, context }) => {
		const account = await createAccount();
		await signInAs(context, account);
		await page.goto('/chats', { waitUntil: 'networkidle' });
		await expect(page.getByRole('link', { name: 'You' })).toHaveCount(0);
		await expect(page.getByRole('heading', { level: 1, name: 'Chats' })).toBeVisible();
		await expect(page.getByText('Every conversation with the crew, pinned ones first.')).toBeVisible();
	});
});

test('a chat on a phone: New chat, the nav bar, the bubble, the action bar, and the sheets', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/chat/new', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'What should the crew pick up?' })).toBeVisible();
	await expect(page.getByRole('navigation', { name: 'Main' })).toHaveCount(0);
	// The pen's own starters (kEp8c): Nomi's is always there.
	await expect(page.getByRole('button', { name: /What can I build in 10 minutes\?/ })).toBeVisible();
	await page.getByRole('textbox', { name: 'Message' }).fill('How much did I spend on food in October?');
	await page.getByRole('button', { name: 'Send' }).click();
	await expect(page).toHaveURL(/\/chat\/[0-9a-f-]{36}$/);
	const id = page.url().split('/').pop()!;
	const reply = page.getByRole('article', { name: 'Nomi' });
	await expect(reply.getByText('This is a fake response for local development and testing.')).toBeVisible();

	// The round action bar: Like shows at once and is kept (opened again so the finished reply is
	// the one clicked, not the live one it replaces).
	await page.goto(`/chat/${id}`, { waitUntil: 'networkidle' });
	const like = reply.getByRole('button', { name: 'Good reply' });
	const saved = page.waitForResponse((response) => response.url().endsWith('/feedback') && response.request().method() === 'PUT');
	await like.click();
	await expect(like).toHaveAttribute('aria-pressed', 'true');
	expect((await saved).ok()).toBe(true);
	await page.reload({ waitUntil: 'networkidle' });
	await expect(reply.getByRole('button', { name: 'Good reply' })).toHaveAttribute('aria-pressed', 'true');

	// A thread of one day has no date divider (Answer yr0gh).
	await expect(page.getByText('Today', { exact: true })).toHaveCount(0);

	// More: the reply's sheet, then Regenerate's own sheet (each result kept as a version, then the
	// other models the chat can move to), then try again (which asks the backend).
	type Options = { groups: { models: { key: string; enabled: boolean }[] }[]; current: { key: string } | null };
	const options = (await (await api(account, '/api/llm/model-options')).json()) as Options;
	const others = options.groups.flatMap((group) => group.models).filter((model) => model.enabled && model.key !== options.current?.key);
	await reply.getByRole('button', { name: 'More' }).click();
	await expect(page.getByRole('dialog').getByRole('button', { name: /Try another model/ })).toHaveCount(others.length ? 1 : 0);
	await page.getByRole('dialog').getByRole('button', { name: 'Regenerate' }).click();
	await expect(page.getByRole('dialog').getByText('Each result is kept as a version')).toBeVisible();
	await expect(page.getByRole('dialog').getByText('With another model')).toHaveCount(others.length ? 1 : 0);
	const regenerated = page.waitForResponse((response) => response.url().endsWith('/regenerate') && response.request().method() === 'POST');
	await page.getByRole('dialog').getByRole('button', { name: 'Try again' }).click();
	expect((await regenerated).ok()).toBe(true);
	await expect(page.getByRole('dialog')).toHaveCount(0);

	// The nav bar's More is the chat's sheet (how many messages, who answers): rename, then pin.
	await page.getByRole('button', { name: 'Chat options' }).click();
	await expect(page.getByRole('dialog').getByText(/^\d+ messages · Nomi$/)).toBeVisible();
	await page.getByRole('dialog').getByRole('button', { name: 'Rename' }).click();
	await page.getByRole('textbox', { name: 'Chat name' }).fill('Belanja makan Oktober');
	await page.getByRole('button', { name: 'Save name' }).click();
	await expect(page.getByRole('heading', { name: 'Belanja makan Oktober' })).toBeVisible();
	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Pin to top' }).click();
	type Sessions = { sessions: { id: string; title: string | null; pinned: boolean }[] };
	await expect.poll(async () => ((await (await api(account, '/api/sessions')).json()) as Sessions).sessions.find((one) => one.id === id)).toMatchObject({ title: 'Belanja makan Oktober', pinned: true });

	// Back is Chats.
	await page.getByRole('button', { name: 'Back' }).click();
	await expect(page).toHaveURL(/\/chats$/);
});

test('Projects on a phone: the header, New project from its sheet, the card’s sheet, and Sort', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/projects', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Projects' })).toBeVisible();
	await expect(page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Projects' })).toHaveAttribute('aria-current', 'page');
	await expect(page.getByText('No projects yet')).toBeVisible();

	// New: the sheet's composer starts it, and it opens where Koda builds it.
	await page.getByRole('button', { name: 'New', exact: true }).click();
	const sheet = page.getByRole('dialog', { name: 'New project' });
	await sheet.getByRole('textbox', { name: 'Describe an app to build' }).fill('A one-page menu for Warung Kopi');
	await sheet.getByRole('button', { name: 'Start building' }).click();
	await expect(page).toHaveURL(/\/projects\/[0-9a-f-]{36}$/);
	const original = page.url().split('/').pop()!;

	// Back on the list: the phone card, its ⋯ sheet, Duplicate.
	await page.goto('/projects', { waitUntil: 'networkidle' });
	const card = page.getByRole('article').first();
	await expect(card).toBeVisible();
	const name = (await card.getAttribute('aria-label'))!;
	await card.getByRole('button', { name: `${name} actions` }).click();
	const actions = page.getByRole('dialog', { name });
	await expect(actions.getByRole('button', { name: 'Rename' })).toBeVisible();
	await actions.getByRole('button', { name: 'Duplicate' }).click();
	type Projects = { projects: unknown[] };
	await expect.poll(async () => ((await (await api(account, '/api/projects')).json()) as Projects).projects.length).toBe(2);

	// Stop: an action sheet; Keep building leaves it be.
	const stopping = page.getByRole('button', { name: 'Stop' }).first();
	if (await stopping.isVisible()) {
		await stopping.click();
		const ask = page.getByRole('dialog', { name: /Stop building/ });
		await expect(ask.getByRole('button', { name: 'Stop building' })).toBeVisible();
		await ask.getByRole('button', { name: 'Keep building' }).click();
		await expect(ask).toHaveCount(0);
	}

	// Delete the copy: its sheet wants the name typed.
	await page.goto('/projects', { waitUntil: 'networkidle' });
	type Listed = { projects: { id: string; name: string }[] };
	const copyRow = ((await (await api(account, '/api/projects')).json()) as Listed).projects.find((one) => one.id !== original)!;
	const copyName = copyRow.name;
	const copy = page.locator(`[data-project="${copyRow.id}"]`).getByRole('article');
	await copy.getByRole('button', { name: `${copyName} actions` }).click();
	await page.getByRole('dialog', { name: copyName }).getByRole('button', { name: 'Delete project' }).click();
	const remove = page.getByRole('dialog', { name: `Delete ${copyName}?` });
	await expect(remove.getByRole('button', { name: 'Delete project' })).toBeDisabled();
	await remove.getByRole('textbox', { name: `Type ${copyName} to confirm` }).fill(copyName);
	await remove.getByRole('button', { name: 'Delete project' }).click();
	await expect.poll(async () => ((await (await api(account, '/api/projects')).json()) as Projects).projects.length).toBe(1);

	// Sort: a sheet, the chosen one checked.
	await page.getByRole('button', { name: 'Sort' }).click();
	const sort = page.getByRole('dialog', { name: 'Sort projects' });
	await sort.getByRole('button', { name: /Name/ }).click();
	await page.getByRole('button', { name: 'Sort' }).click();
	await expect(page.getByRole('dialog', { name: 'Sort projects' }).getByRole('button', { name: /Name/ })).toHaveAttribute('aria-pressed', 'true');
	// The phone's order and words (M7SCRS).
	await expect(page.getByRole('dialog', { name: 'Sort projects' }).getByRole('button')).toHaveText(['', 'Updated', 'Status · needs you first', 'Name · A–Z', 'Created']);
	await page.keyboard.press('Escape');

	// Searching: Cancel takes Sort's place and the chips count what's found (wDi32); no match is
	// the phone's own, with Clear search (OC2PS).
	const search = page.getByRole('searchbox', { name: 'Search projects' });
	await search.fill('zzz-nothing');
	await expect(page.getByRole('button', { name: 'Sort' })).toHaveCount(0);
	await expect(page.getByRole('radio', { name: /^All/ })).toHaveText(/^All\s*0$/);
	await expect(page.getByText('No projects match “zzz-nothing”')).toBeVisible();
	await page.getByRole('button', { name: 'Clear search' }).last().click();
	await expect(search).toHaveValue('');
	await search.fill('zzz');
	await page.getByRole('button', { name: 'Cancel' }).click();
	await expect(search).toHaveValue('');
	await expect(page.getByRole('button', { name: 'Sort' })).toBeVisible();
	await expect(page.getByRole('radio', { name: /^All/ })).toHaveText(/^All\s*1$/);

	// The workspace pill: the workspaces as cards, the boundary, Create workspace (a9NrP, C8evkZ).
	await page.getByRole('button', { name: /^Workspace: / }).click();
	const spaces = page.getByRole('dialog', { name: 'Workspaces' });
	await expect(spaces.getByText('Shared in a workspace')).toBeVisible();
	await expect(spaces.getByText('Always personal')).toBeVisible();
	await expect(spaces.getByRole('button', { name: 'Create workspace' })).toBeVisible();
	await page.keyboard.press('Escape');

	// The project's own screen asks Koda from the pen's ask bar (kB2Dt).
	await page.getByRole('article').first().getByRole('heading', { level: 3 }).getByRole('button').click();
	await expect(page.getByRole('textbox', { name: 'Ask Koda to change something' })).toBeVisible();
});

test('a chat’s controls on a phone: your message’s sheet and editing, a reply’s sheet and dislike, share, delete', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/chat/new', { waitUntil: 'networkidle' });
	await page.getByRole('textbox', { name: 'Message' }).fill('How much did I spend on food in October?');
	await page.getByRole('button', { name: 'Send' }).click();
	await expect(page).toHaveURL(/\/chat\/[0-9a-f-]{36}$/);
	const id = page.url().split('/').pop()!;
	await page.goto(`/chat/${id}`, { waitUntil: 'networkidle' });
	const reply = page.getByRole('article', { name: 'Nomi' });
	await expect(reply.getByText('This is a fake response for local development and testing.')).toBeVisible();

	// Long-pressing your message: its sheet, then editing it in place.
	const mine = page.getByText('How much did I spend on food in October?');
	const at = (await mine.boundingBox())!;
	await page.mouse.move(at.x + 20, at.y + at.height / 2);
	await page.mouse.down();
	await page.waitForTimeout(650);
	await page.mouse.up();
	const yours = page.getByRole('dialog', { name: 'Your message' });
	await expect(yours.getByRole('button')).toHaveText(['', 'Edit and resend', 'Copy text', 'Select text']);
	// Opened by a long press, the sheet has the focus, not its close (no ring on Close: rQ4w3).
	await expect(yours.getByRole('button', { name: 'Close' })).not.toBeFocused();
	// Your message is lifted over the scrim, above the sheet (nzT7f).
	await expect(yours.getByText('How much did I spend on food in October?')).toBeVisible();
	await yours.getByRole('button', { name: 'Edit and resend' }).click();
	const editor = page.getByRole('textbox', { name: 'Your message' });
	await expect(editor).toBeFocused();
	await expect(page.getByText('saves as version 2')).toBeVisible();
	await editor.fill('How much did I spend on food in October, without office lunches?');
	await page.getByRole('button', { name: 'Send' }).first().click();
	await expect(page.getByText('How much did I spend on food in October, without office lunches?')).toBeVisible();

	// Select text selects your message where it stands (once the edited turn has settled).
	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.getByRole('article', { name: 'Nomi' }).last().getByRole('button', { name: 'More' })).toBeVisible();
	const edited = page.getByText('How much did I spend on food in October, without office lunches?');
	const spot = (await edited.boundingBox())!;
	await page.mouse.move(spot.x + 20, spot.y + spot.height / 2);
	await page.mouse.down();
	await page.waitForTimeout(650);
	await page.mouse.up();
	await page.getByRole('dialog', { name: 'Your message' }).getByRole('button', { name: 'Select text' }).click();
	await expect.poll(() => page.evaluate(() => getSelection()?.toString())).toBe('How much did I spend on food in October, without office lunches?');

	// A reply's sheet: Bad opens the dislike sheet, sent with a reason.
	await page.getByRole('article', { name: 'Nomi' }).last().getByRole('button', { name: 'More' }).click();
	const sheet = page.getByRole('dialog', { name: 'Reply' });
	await expect(sheet.getByRole('button', { name: 'Good' })).toBeVisible();
	await sheet.getByRole('button', { name: 'Bad' }).click();
	const why = page.getByRole('dialog', { name: 'What went wrong?' });
	await expect(why.getByRole('group', { name: 'What went wrong?' }).getByRole('button')).toHaveText(['Not accurate', 'Wrong crew member', "Didn't do what I asked", 'Too long', 'Out of date', 'Other']);
	await why.getByRole('button', { name: 'Not accurate' }).click();
	await why.getByRole('button', { name: 'Send feedback' }).click();
	await expect(page.getByText('Thanks. The crew learns from this.')).toBeVisible();

	// Share: the phone's sheet.
	await page.getByRole('article', { name: 'Nomi' }).last().getByRole('button', { name: 'Share' }).click();
	await expect(page.getByRole('dialog', { name: 'Share' }).getByRole('button', { name: 'Copy link' })).toBeVisible();
	await expect(page.getByRole('dialog', { name: 'Share' }).getByText('Read-only, no sign-in', { exact: true })).toBeVisible();
	await page.keyboard.press('Escape');

	// Delete reply (Share & delete, steps 4–5): asked in an action sheet, then a placeholder with
	// Undo; undone it's back, and left alone it's deleted for good after ten seconds.
	type Messages = { messages: { id: string }[] };
	const count = async () => ((await (await api(account, `/api/sessions/${id}/messages`)).json()) as Messages).messages.length;
	const before = await count();
	const deleteLast = async () => {
		await page.getByRole('article', { name: 'Nomi' }).last().getByRole('button', { name: 'More' }).click();
		await page.getByRole('dialog', { name: 'Reply' }).getByRole('button', { name: 'Delete reply' }).click();
		const confirm = page.getByRole('dialog', { name: 'Delete this reply?' });
		await expect(confirm.getByText('Your message stays so you can ask again. Things the crew already did aren’t undone.')).toBeVisible();
		await confirm.getByRole('button', { name: 'Delete reply' }).click();
		await expect(page.getByText("You deleted Nomi's reply")).toBeVisible();
	};
	await deleteLast();
	await page.getByText("You deleted Nomi's reply").locator('..').getByRole('button', { name: 'Undo' }).click();
	await expect(page.getByText("You deleted Nomi's reply")).toHaveCount(0);
	await deleteLast();
	await expect.poll(count, { timeout: 20_000 }).toBe(before - 1);

	// Delete asks in an action sheet; Cancel keeps the chat.
	await page.getByRole('button', { name: 'Chat options' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Delete chat' }).click();
	const ask = page.getByRole('dialog', { name: 'Delete this chat?' });
	await expect(ask.getByText(/^\d+ messages and their cards are removed\. Reminders, money records and sent emails stay\.$/)).toBeVisible();
	await expect(ask.getByRole('button', { name: 'Delete chat' })).toBeVisible();
	await ask.getByRole('button', { name: 'Cancel' }).click();
	await expect(page).toHaveURL(new RegExp(`/chat/${id}$`));
});

test('a reply’s thinking on a phone sits under its Mobile byline, counted, and opens in place (Watch the crew think, phone)', async ({ page, context }) => {
	const account = await createAccount();
	const id = await startChat(account, 'Belanja makan Oktober');
	await signInAs(context, account);
	await page.goto(`/chat/${id}`, { waitUntil: 'networkidle' });
	const replies = page.getByRole('article', { name: 'Nomi' });
	await expect(replies.getByText('This is a fake response for local development and testing.')).toHaveCount(1);

	await page.getByRole('textbox', { name: 'Message' }).fill('Satu lagi, ya');
	await page.getByRole('button', { name: 'Send' }).click();
	await expect(replies.getByText('This is a fake response for local development and testing.')).toHaveCount(2);
	const reply = replies.last();
	const thought = reply.getByRole('button', { name: /^(Thought for \d+s|Thinking) 10 words$/ });
	await expect(thought).toHaveAttribute('aria-expanded', 'false');
	await expect(thought).toContainText('(10)');

	const name = reply.getByText('Nomi', { exact: true }).first();
	const [row, byline] = [(await thought.boundingBox())!, (await name.boundingBox())!];
	expect(row.y).toBeGreaterThan(byline.y + byline.height);
	expect(row.x).toBeLessThan(byline.x);
	expect(row.x).toBeGreaterThanOrEqual(16);

	await thought.click();
	await expect(thought).toHaveAttribute('aria-expanded', 'true');
	const body = reply.getByText('Thinking through a fake response for local development and testing.');
	await expect(body).toBeVisible();
	const text = (await body.boundingBox())!;
	expect(text.x + text.width).toBeLessThanOrEqual(390 - 16 + 1);
	await thought.click();
	await expect(thought).toHaveAttribute('aria-expanded', 'false');
	await expect(body).toHaveCount(0);
});
