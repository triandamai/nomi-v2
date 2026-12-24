import { expect, test, type Page } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { fromProfile, pickTheme } from './support/profile';
import { BACKEND_URL } from './support/env';

// The signed-in app shell against the real backend (App / Home Vr4nn, the account menu LkJLt and
// the workspace switcher t24cE): who's signed in, their counts, theme, workspaces, and
// signing out, here or from another device.

const json = async <T>(response: Promise<Response>): Promise<T> => (await response).json() as Promise<T>;

/** The account's first workspace, made at sign-up. */
async function firstWorkspace(account: Account): Promise<{ id: string; name: string }> {
	return (await json<{ orgs: { id: string; name: string }[] }>(api(account, '/api/orgs'))).orgs[0];
}

const rail = (page: Page) => page.getByRole('complementary', { name: 'Primary navigation' });
const sidebar = (page: Page) => page.getByRole('navigation', { name: 'Workspace navigation' });
const settings = (page: Page) => page.getByRole('navigation', { name: 'Settings', exact: true });

/** Opens the app once it has hydrated: before then a click reaches only the server's markup. */
async function open(page: Page, path = '/') {
	await page.goto(path, { waitUntil: 'networkidle' });
}

test('someone signed out signs in first, and comes back to where they were going', async ({ request }) => {
	// The bare front door is the landing page; anywhere in particular asks to sign in first.
	const front = await request.get('/', { maxRedirects: 0 });
	expect([front.status(), front.headers().location]).toEqual([303, '/welcome']);
	for (const [path, back] of [
		['/chats', '%2Fchats'],
		['/?from=email', '%2F%3Ffrom%3Demail'],
	]) {
		const response = await request.get(path, { maxRedirects: 0 });
		expect(response.status()).toBe(303);
		expect(response.headers().location).toBe(`/sign-in?redirect_to=${back}`);
	}
});

test('the sidebar shows the person, their workspace, their counts and recents', async ({ page, context }) => {
	const account = await createAccount({ workspace: 'Kopi Kita' });
	await api(account, '/api/profile', { method: 'PUT', body: JSON.stringify({ display_name: 'Dinda Rahma' }) });
	const { session_id } = await json<{ session_id: string }>(api(account, '/api/sessions', { method: 'POST' }));
	await api(account, `/api/sessions/${session_id}/messages`, { method: 'POST', body: JSON.stringify({ text: 'Budget belanja Oktober' }) });
	const workspace = await firstWorkspace(account);
	expect((await api(account, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: workspace.id }) })).ok).toBe(true);

	await signInAs(context, account);
	await open(page);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('What are we building, Dinda?');

	await open(page, '/inbox');
	await expect(rail(page).getByRole('button', { name: 'Dinda Rahma' })).toBeVisible();
	await expect(rail(page).getByRole('link', { name: 'Inbox' })).toHaveAttribute('aria-current', 'page');

	await open(page, '/chats');
	await expect(sidebar(page).locator(`a[href="/chat/${session_id}"]`)).toHaveText(/now/);
	await expect(sidebar(page).getByRole('button', { name: /plan/ })).toBeVisible();

	await open(page, '/projects');
	await expect(page.getByRole('radio', { name: /^All/ })).toHaveText(/All\s*1/);
	await open(page, '/settings/workspaces');
	await expect(page.getByRole('combobox', { name: 'Workspaces' }).locator('option:checked')).toHaveText('Kopi Kita');
});

test('the side panel is there on Home and Chats, and slides out of the way on Projects, Schedule and Inbox', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await open(page);
	const visit = async (name: string) => {
		await rail(page).getByRole('link', { name, exact: true }).click();
		await expect(page.getByRole('heading', { level: 1, name, exact: true })).toBeVisible();
	};
	await rail(page).evaluate((menu) => menu.setAttribute('data-first', ''));
	const starts: number[] = [];
	await expect(sidebar(page)).toBeVisible();
	for (const name of ['Projects', 'Schedule', 'Inbox']) {
		await visit(name);
		await expect(sidebar(page)).toHaveCount(0);
		const title = await page.getByRole('heading', { level: 1, name, exact: true }).boundingBox();
		starts.push(Math.round(title?.x ?? 0));
	}
	expect(new Set(starts).size).toBe(1);
	await rail(page).getByRole('link', { name: 'Inbox', exact: true }).click();
	await expect(sidebar(page)).toBeVisible();
	await visit('Projects');
	await expect(sidebar(page)).toHaveCount(0);
	await rail(page).getByRole('link', { name: 'Chats', exact: true }).click();
	await expect(sidebar(page)).toBeVisible();
	await expect(rail(page)).toHaveAttribute('data-first', '');
});

test('a page that fails says so inside the app, with the menu still there', async ({ page, context }) => {
	await signInAs(context, await createAccount());
	await open(page, '/inbox');
	const failed = { type: 'data', nodes: [{ type: 'skip' }, { type: 'skip' }, { type: 'error', error: { message: 'Internal Error' }, status: 500 }] };
	await page.route('**/projects/__data.json**', (route) => route.fulfill({ json: failed }));
	await rail(page).getByRole('link', { name: 'Projects', exact: true }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Something broke on our side' })).toBeVisible();
	await expect(rail(page).getByRole('link', { name: 'Projects', exact: true })).toHaveAttribute('aria-current', 'page');
	await page.unroute('**/projects/__data.json**');
	await page.getByRole('button', { name: 'Try again' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Projects', exact: true })).toBeVisible();
});

test('the theme picked in the sidebar applies at once and stays after a reload', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.emulateMedia({ colorScheme: 'dark' });
	await open(page, '/inbox');

	await pickTheme(page, 'Light');
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
	await expect.poll(async () => (await json<{ theme: string }>(api(account, '/api/preferences'))).theme).toBe('light');

	await page.reload({ waitUntil: 'networkidle' });
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');

	await pickTheme(page, 'Dark');
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
	await expect.poll(async () => (await json<{ theme: string }>(api(account, '/api/preferences'))).theme).toBe('dark');
});

test('on System the first page a light device gets is already light', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await page.emulateMedia({ colorScheme: 'light' });
	const html = await (await context.request.get('/inbox')).text();
	expect(html).toMatch(/<div[^>]*data-nv-root[^>]*data-theme="system"/);
});

test('a new workspace can be made, then picked for projects, and that stays', async ({ page, context }) => {
	const account = await createAccount({ workspace: 'E2E space' });
	await signInAs(context, account);
	await open(page, '/inbox');
	await fromProfile(page, 'link', 'Settings');
	await settings(page).getByRole('link', { name: 'Workspace settings' }).click();
	const which = page.getByRole('combobox', { name: 'Workspaces' });
	await expect(which.locator('option:checked')).toHaveText('E2E space');

	await page.getByRole('button', { name: 'New workspace' }).click();
	const dialog = page.getByRole('dialog', { name: 'Create a workspace' });
	await expect(dialog.getByRole('button', { name: 'Create' })).toBeDisabled();
	await dialog.getByRole('textbox', { name: 'Name' }).fill('Warung Dinda');
	await dialog.getByRole('button', { name: 'Create' }).click();
	await expect(dialog).toBeHidden();
	await expect(which.locator('option:checked')).toHaveText('Warung Dinda');

	const chosen = async () => {
		const list = await json<{ project_org_id: string; orgs: { id: string; name: string }[] }>(api(account, '/api/orgs'));
		return list.orgs.find((org) => org.id === list.project_org_id)?.name;
	};
	await expect.poll(chosen).toBe('Warung Dinda');
	const before = page.url();
	await which.selectOption('E2E space');
	await expect.poll(chosen).toBe('E2E space');
	await expect(page).not.toHaveURL(before);
	await page.reload({ waitUntil: 'networkidle' });
	await expect(which.locator('option:checked')).toHaveText('E2E space');
});

test('logging out ends the sign-in: it lands on sign in, and the app asks for it again', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page, '/inbox');

	await fromProfile(page, 'link', 'Settings');
	await settings(page).getByRole('button', { name: 'Log out' }).click();
	await expect(page).toHaveURL(/\/sign-in$/);
	expect((await context.cookies()).map((cookie) => cookie.name)).not.toContain('refresh_token');

	// The backend no longer renews it.
	const refreshed = await fetch(`${BACKEND_URL}/api/auth/refresh`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ refresh_token: account.tokens.refresh_token }) });
	expect(refreshed.status).toBe(401);

	// Signed out, the front door is the landing page; anywhere else asks to sign in again.
	expect((await page.request.get('/', { maxRedirects: 0 })).headers().location).toBe('/welcome');
	expect((await page.request.get('/chats', { maxRedirects: 0 })).headers().location).toBe('/sign-in?redirect_to=%2Fchats');
});

test('signed out from another device, this one signs out too', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await open(page);
	// This browser is in the person's device list once the app has loaded.
	const deviceId = (await context.cookies()).find((cookie) => cookie.name === 'device_id')?.value;
	await expect.poll(async () => (await json<{ id: string }[]>(api(account, '/api/devices'))).map((device) => device.id)).toContain(deviceId);
	// The live feed is open (it greets nothing, so wait for the shell to settle).
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	await page.waitForTimeout(1000);

	expect((await api(account, `/api/devices/${deviceId}`, { method: 'DELETE' })).status).toBe(204);
	await expect(page).toHaveURL(/\/sign-in$/, { timeout: 15_000 });
	expect((await context.cookies()).map((cookie) => cookie.name)).not.toContain('access_token');
});
