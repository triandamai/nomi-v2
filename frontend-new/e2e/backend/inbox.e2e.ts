import { expect, test, type Page } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { seedNotification } from './support/seed';
import { askApproval, askToMove, askToPublish, homeOf, invite, makeProject } from './support/requests';

type Requests = { approvals: { message_id: string }[]; publish_requests: unknown[]; invites: unknown[]; transfers: unknown[]; count: number };

const waiting = async (account: Account) => (await (await api(account, '/api/inbox/requests')).json()) as Requests;
const unread = async (account: Account) => ((await (await api(account, '/api/notifications')).json()) as { unread: number }).unread;
const row = (page: Page, title: string | RegExp) => page.locator('li[data-entry]').filter({ has: page.getByRole('heading', { name: title }) });
const pill = (page: Page, name: RegExp) => page.getByRole('radiogroup', { name: 'Show', exact: true }).getByRole('radio', { name });

async function openInbox(page: Page) {
	await page.goto('/inbox', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Inbox' })).toBeVisible();
}

test('updates are marked read, opened and all marked read', async ({ page, context }) => {
	const account = await createAccount();
	await seedNotification(account.email, { title: 'Your plan is now Pro', body: '1M tokens a month from today.' });
	await seedNotification(account.email, { title: 'Your chats moved', body: 'See them all in one place.', link: '/chats' });
	await seedNotification(account.email, { kind: 'promo', title: 'Nomi speaks Javanese now', body: 'Try it in any chat.', read: true });
	await signInAs(context, account);
	await openInbox(page);

	await expect(pill(page, /^All 3$/)).toBeVisible();
	await expect(pill(page, /^Unread 2$/)).toBeVisible();
	await expect(pill(page, /^Needs you 0$/)).toBeVisible();
	await expect(row(page, 'Your plan is now Pro').getByText('1M tokens a month from today.')).toBeVisible();

	await pill(page, /^Unread/).click();
	await expect(row(page, 'Nomi speaks Javanese now')).toHaveCount(0);
	await row(page, 'Your plan is now Pro').getByRole('button', { name: 'Mark read' }).click();
	await expect(row(page, 'Your plan is now Pro')).toHaveCount(0);
	await expect(pill(page, /^Unread 1$/)).toBeVisible();

	await row(page, 'Your chats moved').getByRole('button', { name: 'Your chats moved' }).click();
	await expect(page).toHaveURL(/\/chats$/);
	expect(await unread(account)).toBe(0);

	await seedNotification(account.email, { title: 'Usage at 80%', body: 'You have 200k tokens left this month.' });
	await openInbox(page);
	await page.getByRole('button', { name: 'Mark all read' }).click();
	await expect(page.getByText('All marked read')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Mark all read' })).toBeDisabled();
	expect(await unread(account)).toBe(0);
});

test('a crew approval is read, declined with undo, then approved', async ({ page, context }) => {
	const account = await createAccount();
	const { message } = await askApproval(account, { description: 'Send the September invoice to Budi', input: { to: 'budi@warungkopi.id', subject: 'Invoice September' } });
	await signInAs(context, account);
	await openInbox(page);
	const ask = page.locator(`li[data-entry="${message}"]`);
	await expect(pill(page, /^Needs you 1$/)).toBeVisible();

	await ask.getByRole('button', { name: 'Details' }).click();
	await expect(ask.getByText('budi@warungkopi.id')).toBeVisible();

	await ask.getByRole('button', { name: 'Decline' }).click();
	await expect(ask).toHaveCount(0);
	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(ask).toBeVisible();
	expect((await waiting(account)).approvals[0].message_id).toBe(message);

	await ask.getByRole('button', { name: 'Approve' }).click();
	await expect(page.getByText('Approved. Tara carries on now.')).toBeVisible();
	await expect(ask).toHaveCount(0);
	expect((await waiting(account)).count).toBe(0);
});

test('a workspace invite is joined, or declined, and Mark all read never clears it', async ({ page, context }) => {
	const [dewi, sari, budi] = await Promise.all([createAccount({ workspace: 'Warung Kopi' }), createAccount({ workspace: 'Kedai Senja' }), createAccount()]);
	const [joining, declining] = [await invite(dewi, budi), await invite(sari, budi)];
	await seedNotification(budi.email, { title: 'Usage at 80%', body: 'You have 200k tokens left this month.' });
	await signInAs(context, budi);
	await openInbox(page);
	await expect(pill(page, /^Needs you 2$/)).toBeVisible();

	await page.getByRole('button', { name: 'Mark all read' }).click();
	await expect(page.getByText('All marked read')).toBeVisible();
	await expect(pill(page, /^Needs you 2$/)).toBeVisible();

	await page.locator(`li[data-entry="${joining}"]`).getByRole('button', { name: 'Join' }).click();
	await expect(page.getByText('You joined Warung Kopi')).toBeVisible();
	await page.locator(`li[data-entry="${declining}"]`).getByRole('button', { name: 'Decline' }).click();
	await expect(page.getByText('Invite declined')).toBeVisible();
	await expect(page.locator(`li[data-entry="${declining}"]`)).toHaveCount(0);
	expect((await waiting(budi)).count).toBe(0);
	const orgs = ((await (await api(budi, '/api/orgs')).json()) as { orgs: { name: string }[] }).orgs.map((org) => org.name);
	expect(orgs).toContain('Warung Kopi');
	expect(orgs).not.toContain('Kedai Senja');
});

test('a project move is accepted only after it’s confirmed', async ({ page, context }) => {
	const [dewi, budi] = await Promise.all([createAccount(), createAccount({ workspace: 'Budi Studio' })]);
	const project = await makeProject(dewi, 'Prezip');
	await askToMove(dewi, budi, project, 'Prezip');
	await signInAs(context, budi);
	await openInbox(page);
	const move = row(page, /Prezip/).filter({ has: page.getByRole('button', { name: 'Accept' }) });

	await move.getByRole('button', { name: 'Accept' }).click();
	const dialog = page.getByRole('dialog', { name: 'Move Prezip to Budi Studio?' });
	await dialog.getByRole('button', { name: 'Cancel' }).click();
	expect((await waiting(budi)).transfers).toHaveLength(1);

	await move.getByRole('button', { name: 'Accept' }).click();
	await dialog.getByRole('button', { name: 'Accept the move' }).click();
	await expect(page.getByText('Prezip is now in Budi Studio')).toBeVisible();
	const { projects } = (await (await api(budi, `/api/projects?org_id=${await homeOf(budi)}`)).json()) as { projects: { id: string }[] };
	expect(projects.map((one) => one.id)).toContain(project);
});

test('a teammate’s publish request is confirmed before it goes out, and can be declined', async ({ page, context }) => {
	const [owner, sari] = await Promise.all([createAccount(), createAccount()]);
	const project = await makeProject(owner, 'Kedai Senja');
	await askToPublish(owner, sari, project, 'New menu page');
	await signInAs(context, owner);
	await openInbox(page);
	const ask = row(page, /Kedai Senja/).filter({ has: page.getByRole('button', { name: 'Publish' }) });

	await ask.getByRole('button', { name: 'Publish' }).click();
	await page.getByRole('dialog', { name: 'Publish Kedai Senja?' }).getByRole('button', { name: 'Cancel' }).click();
	expect((await waiting(owner)).publish_requests).toHaveLength(1);

	await ask.getByRole('button', { name: 'Decline' }).click();
	await expect(page.getByText(/^Declined .+’s request$/)).toBeVisible();
	await expect(ask).toHaveCount(0);
	expect((await waiting(owner)).count).toBe(0);
});
