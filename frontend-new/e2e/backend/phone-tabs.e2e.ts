import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedNotification } from './support/seed';

// Home, Inbox and You on a phone against the real backend (Flow / Mobile — Home, Inbox & You):
// each tab's own screen with its large title, and what it does.

const PDF = Buffer.from(
	'%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj 2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj 3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>endobj 4 0 obj<</Length 44>>stream\nBT /F1 12 Tf 20 100 Td (Oct) Tj ET\nendstream endobj 5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF',
);
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true });

test('Home on a phone: the greeting by first name, the slide-out drawer, a file attached, and asking starts a chat', async ({ page, context }) => {
	const account = await createAccount();
	expect((await api(account, '/api/profile', { method: 'PUT', body: JSON.stringify({ display_name: 'Budi Santoso' }) })).ok).toBe(true);
	await signInAs(context, account);
	await page.goto('/', { waitUntil: 'networkidle' });

	await expect(page.getByRole('heading', { level: 1 })).toHaveText('What are we building, Budi?');
	await page.getByRole('button', { name: 'Open navigation menu' }).click();
	const drawer = page.getByRole('dialog', { name: 'Main' });
	await expect(drawer.getByRole('link', { name: 'Home' })).toHaveAttribute('aria-current', 'page');
	await page.keyboard.press('Escape');
	await expect(drawer).toHaveCount(0);

	await page.getByRole('button', { name: 'Attach file' }).click();
	const chooser = page.waitForEvent('filechooser');
	await page.getByRole('dialog').getByRole('button', { name: 'Attach' }).click();
	await (await chooser).setFiles({ name: 'bca-oct-2026.pdf', mimeType: 'application/pdf', buffer: PDF });
	await expect(page.getByRole('group', { name: 'bca-oct-2026.pdf' })).toContainText('PDF');

	await page.getByRole('textbox', { name: 'Prompt' }).fill('What can I build in 10 minutes?');
	await page.getByRole('button', { name: 'Ask Nomi' }).click();
	await expect(page).toHaveURL(/\/chat\/[0-9a-f-]{36}$/);
	await expect(page.getByRole('main').getByText('bca-oct-2026.pdf')).toBeVisible();
});

test('the Inbox on a phone: updates to read, Mark all read, and the all-clear', async ({ page, context }) => {
	const account = await createAccount();
	await seedNotification(account.email, { title: 'Your plan is now Pro', body: '1M tokens a month from today.' });
	await seedNotification(account.email, { title: 'Your chats moved', body: 'See them all in one place.', link: '/chats' });
	await seedNotification(account.email, { title: 'Usage at 80%', body: 'You have 200k tokens left this month.' });
	await signInAs(context, account);
	await page.goto('/inbox', { waitUntil: 'networkidle' });

	await expect(page.getByRole('heading', { level: 1, name: 'Inbox' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Open navigation menu' })).toBeVisible();
	const filters = page.getByRole('radiogroup', { name: 'Show', exact: true });
	await filters.getByRole('radio', { name: /^Unread 3$/ }).click();

	const plan = page.getByRole('article', { name: 'Your plan is now Pro' });
	await plan.getByRole('button', { name: 'Mark read' }).click();
	await expect(plan).toHaveCount(0);
	await expect(filters.getByRole('radio', { name: /^Unread 2$/ })).toBeVisible();

	await page.getByRole('button', { name: 'Mark all read' }).click();
	await expect(page.getByText('All marked read')).toBeVisible();
	await expect(page.getByText('No unread updates')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Mark all read' })).toBeDisabled();
	expect(((await (await api(account, '/api/notifications')).json()) as { unread: number }).unread).toBe(0);
	await page.getByRole('button', { name: 'Show all' }).click();
});

test('Settings on a phone: opened from the drawer, shows profile, plan, grouped settings, back, and Log out', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.goto('/', { waitUntil: 'networkidle' });
	await page.getByRole('button', { name: 'Open navigation menu' }).click();
	await page.getByRole('dialog', { name: 'Main' }).getByRole('link', { name: 'Settings' }).click();
	await expect(page).toHaveURL(/\/settings$/);

	await expect(page.getByRole('heading', { level: 1, name: 'Settings' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Open navigation menu' })).toBeVisible();
	await expect(page.getByRole('link', { name: /Profile/ }).first()).toHaveAttribute('href', '/settings/profile');
	await expect(page.getByRole('meter')).toBeVisible();
	await expect(page.getByRole('link', { name: /Plan & usage/ })).toHaveAttribute('href', '/settings/plan');
	for (const group of ['Account', 'AI', 'Workspace']) await expect(page.getByRole('region', { name: group })).toBeVisible();

	// A settings page is a screen inside You, with the way back.
	await page.getByRole('region', { name: 'AI' }).getByRole('link', { name: /Crew/ }).click();
	await expect(page).toHaveURL(/\/settings\/crew$/);
	await page.getByRole('main').getByRole('link', { name: 'You', exact: true }).click();
	await expect(page).toHaveURL(/\/settings$/);

	await page.getByRole('button', { name: 'Log out' }).click();
	await expect(page).toHaveURL(/\/sign-in/);
});

test.describe('on a desktop', () => {
	test.use({ viewport: { width: 1512, height: 862 }, userAgent: undefined, hasTouch: false });
	test('Settings still opens on Profile', async ({ page, context }) => {
		const account = await createAccount();
		await signInAs(context, account);
		await page.goto('/settings', { waitUntil: 'networkidle' });
		await expect(page).toHaveURL(/\/settings\/profile$/);
	});
});
