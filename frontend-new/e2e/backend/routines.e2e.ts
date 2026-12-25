import { expect, test, type Page } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { askApproval } from './support/requests';
import { finishRun, runWaitsFor } from './support/seed';

type Listed = { id: string; name: string; status: string; agent: string; repeat: string; time: string; quiet: boolean; last_run: { id: string; status: string } | null };

const PHONE = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1' };
const routines = async (account: Account) => ((await (await api(account, '/api/routines')).json()) as { routines: Listed[] }).routines;
const panel = (page: Page, name: string) => page.getByRole('dialog', { name, exact: true });
const planned = (page: Page, name: string) => page.getByRole('button', { name: new RegExp(`^${name}, .*planned$`) }).first();
const make = async (account: Account, name: string, extra: Record<string, unknown> = {}) =>
	(await (await api(account, '/api/routines', { method: 'POST', body: JSON.stringify({ name, instruction: 'List the invoices nobody paid yet.', agent: 'money', repeat: 'daily', time: '08:00', ...extra }) })).json()) as Listed;
const MODEL_FAILS = '__SIMULATE_TURN_FAILURE__';
const comingWeek = () => `/schedule?date=${new Date(Date.now() + 7 * 86_400_000).toISOString().slice(0, 10)}`;

async function openRoutines(page: Page) {
	await page.goto('/', { waitUntil: 'networkidle' });
	await page.getByRole('complementary', { name: 'Primary navigation' }).getByRole('link', { name: 'Schedule' }).click();
	await expect(page).toHaveURL(/\/schedule$/);
	await expect(page.getByRole('heading', { level: 1, name: 'Schedule' })).toBeVisible();
}

test('someone is given work, fixed where the form says, and shows up on the days they do it', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openRoutines(page);
	await expect(page.getByText('Hand the crew something to do on repeat')).toBeVisible();

	await page.getByRole('button', { name: 'New routine' }).click();
	const form = panel(page, 'New routine');
	await form.getByRole('button', { name: 'Create routine' }).click();
	await expect(form.getByText('Give it a name.')).toBeVisible();

	await form.getByRole('radio', { name: 'Dana' }).check({ force: true });
	await form.getByLabel('Name').fill('Unpaid invoices');
	await form.getByLabel('What should the crew do?').fill('List the invoices nobody paid yet.');
	await form.getByLabel('Repeats').selectOption({ label: 'Every week' });
	await form.getByLabel('Day').selectOption({ label: 'Friday' });
	await form.getByLabel('Time').fill('16:30');
	await form.getByRole('switch', { name: 'Only tell me if something needs attention' }).click();
	await form.getByRole('button', { name: 'Create routine' }).click();
	await expect(form).toHaveCount(0);
	expect(await routines(account)).toMatchObject([{ name: 'Unpaid invoices', agent: 'money', repeat: 'weekly', time: '16:30', quiet: true }]);

	await page.goto(comingWeek(), { waitUntil: 'networkidle' });
	await expect(page.getByRole('row', { name: /Dana/ }).getByRole('button', { name: 'Unpaid invoices, 16:30, planned' })).toHaveCount(1);
	await planned(page, 'Unpaid invoices').click();
	const opened = panel(page, 'Unpaid invoices');
	await opened.getByLabel('Repeats').selectOption({ label: 'Weekdays' });
	await opened.getByRole('button', { name: 'Save' }).click();
	await expect.poll(async () => (await routines(account))[0].repeat).toBe('weekdays');
	await expect(page.getByRole('button', { name: 'Unpaid invoices, 16:30, planned' })).toHaveCount(5);
});

test('a starter fills the form in', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openRoutines(page);
	await page.getByRole('button', { name: 'Unpaid invoices every Monday' }).click();
	const form = panel(page, 'New routine');
	await expect(form.getByRole('radio', { name: 'Dana' })).toBeChecked();
	const faces = await form.getByRole('radio').count();
	await expect(form.locator('[data-live="mounted"]')).toHaveCount(faces);
	await expect(form.locator('[data-mood="happy"]')).toHaveCount(1);
	await form.getByText('Kala', { exact: true }).locator('..').locator('[data-live]').hover();
	await expect(form.locator('[data-mood="happy"]')).toHaveCount(2);
	await form.getByRole('button', { name: 'Create routine' }).click();
	await expect.poll(() => routines(account)).toMatchObject([{ name: 'Unpaid invoices', agent: 'money', repeat: 'weekly' }]);
});

test('someone’s routine is paused, turned back on and deleted', async ({ page, context }) => {
	const account = await createAccount();
	await make(account, 'Morning sales');
	await signInAs(context, account);
	await openRoutines(page);

	await page.getByRole('button', { name: 'See Dana’s routines' }).click();
	const dana = panel(page, 'Dana');
	await dana.getByRole('switch').click();
	await expect(page.getByText('Morning sales is paused')).toBeVisible();
	expect((await routines(account))[0].status).toBe('paused');
	await expect(page.getByRole('button', { name: /^Morning sales, .*planned$/ })).toHaveCount(0);
	await dana.getByRole('switch').click();
	await expect.poll(async () => (await routines(account))[0].status).toBe('active');

	await dana.getByRole('button', { name: /^Morning sales/ }).click();
	await panel(page, 'Morning sales').getByRole('button', { name: 'Delete' }).click();
	await panel(page, 'Delete Morning sales?').getByRole('button', { name: 'Delete' }).click();
	await expect(page.getByText('Hand the crew something to do on repeat')).toBeVisible();
	expect(await routines(account)).toEqual([]);
});

test('what they came back with stays on its day and in the results', async ({ page, context }) => {
	const account = await createAccount();
	const { id } = await make(account, 'Morning sales');
	await finishRun(id, { status: 'done', summary: 'Rp 1.250.000 from 9 orders.', hoursAgo: 0 });
	await signInAs(context, account);
	await openRoutines(page);
	const done = page.getByRole('button', { name: /^Morning sales, .*Done$/ });
	await expect(done).toBeVisible();
	await expect(done.getByText('Rp 1.250.000 from 9 orders.')).toHaveCount(0);
	await done.click();
	await expect(panel(page, 'Morning sales').getByText('Rp 1.250.000 from 9 orders.')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(panel(page, 'Morning sales')).toHaveCount(0);
	await expect(page).toHaveURL(/\/schedule$/);
});

test('work that needs an OK is approved right where it waits', async ({ page, context }) => {
	const account = await createAccount();
	const { id } = await make(account, 'Follow up late customers', { agent: 'workspace' });
	const ask = await askApproval(account, { description: 'Send the September invoice to Bu Sri', input: { to: 'bu.sri@example.com', subject: 'Invoice September' } });
	await runWaitsFor(id, ask);
	await signInAs(context, account);
	await openRoutines(page);
	await expect(page.getByRole('button', { name: 'See Tara’s routines' }).getByText('Needs your OK')).toBeVisible();
	await page.getByRole('button', { name: /^Follow up late customers, .*Waiting for your OK$/ }).click();
	const opened = panel(page, 'Follow up late customers');
	await expect(opened.getByText('bu.sri@example.com')).toBeVisible();
	await opened.getByRole('button', { name: 'Approve' }).click();
	await expect(page.getByText('Approved. Tara carries on now.')).toBeVisible();
});

test('a test run is confirmed first, then starts', async ({ page, context }) => {
	const account = await createAccount();
	const { id } = await make(account, 'Morning sales', { instruction: MODEL_FAILS });
	await finishRun(id, { status: 'done', summary: 'Rp 1.250.000 from 9 orders.', hoursAgo: 0 });
	await signInAs(context, account);
	await openRoutines(page);
	await page.getByRole('button', { name: /^Morning sales, .*Done$/ }).click();
	await panel(page, 'Morning sales').getByRole('button', { name: 'Test run' }).click();
	const sure = panel(page, 'Run Morning sales now?');
	await expect(sure.getByText(/uses your plan’s tokens/)).toBeVisible();
	await sure.getByRole('button', { name: 'Run now' }).click();
	await expect(page.getByText('Morning sales is running')).toBeVisible();
	await expect.poll(async () => (await routines(account))[0].last_run?.status).not.toBe('done');
});

test('days, weeks and months can be walked through', async ({ page, context }) => {
	const account = await createAccount();
	await make(account, 'Morning sales');
	await signInAs(context, account);
	await openRoutines(page);
	await page.getByRole('link', { name: 'Later' }).click();
	await expect(page.getByRole('button', { name: 'Morning sales, 08:00, planned' })).toHaveCount(7);
	await page.getByRole('radio', { name: 'Month' }).click();
	await expect(page).toHaveURL(/view=month/);
	await page.getByRole('radio', { name: 'Day' }).click();
	await expect(page.getByRole('button', { name: 'Morning sales, 08:00, planned' })).toHaveCount(1);
	await page.getByRole('link', { name: 'Today' }).click();
	await expect(page).not.toHaveURL(/date=/);
});

test('on a phone, work is given, read and approved from the day', async ({ browser }) => {
	const account = await createAccount();
	const { id } = await make(account, 'Morning sales');
	await finishRun(id, { status: 'done', summary: 'Rp 1.250.000 from 9 orders.', hoursAgo: 0 });
	const waiting = await make(account, 'Follow up late customers', { agent: 'workspace' });
	await runWaitsFor(waiting.id, await askApproval(account, { description: 'Send the September invoice to Bu Sri', input: { to: 'bu.sri@example.com' } }));
	const context = await browser.newContext(PHONE);
	await signInAs(context, account);
	const page = await context.newPage();
	await page.goto('/', { waitUntil: 'networkidle' });
	await page.getByRole('button', { name: 'Open navigation menu' }).tap();
	await page.getByRole('dialog', { name: 'Main' }).getByRole('link', { name: 'Schedule' }).tap();
	await expect(page).toHaveURL(/\/schedule$/);

	await page.getByRole('button', { name: /^Morning sales, .*Done$/ }).tap();
	await expect(panel(page, 'Morning sales').getByText('Rp 1.250.000 from 9 orders.')).toBeVisible();
	await panel(page, 'Morning sales').getByRole('button', { name: 'Close' }).first().tap();

	await page.getByRole('button', { name: /^Follow up late customers, .*Waiting for your OK$/ }).tap();
	await panel(page, 'Follow up late customers').getByRole('button', { name: 'Approve' }).tap();
	await expect(page.getByText('Approved. Tara carries on now.')).toBeVisible();
	await panel(page, 'Follow up late customers').getByRole('button', { name: 'Close' }).first().tap();

	await page.getByRole('button', { name: 'New routine' }).tap();
	const form = panel(page, 'New routine');
	await form.getByText('Kala', { exact: true }).tap();
	await expect(form.getByRole('radio', { name: 'Kala' })).toBeChecked();
	await form.getByLabel('Name').fill('Restock milk');
	await form.getByLabel('What should the crew do?').fill('Check how much milk is left and tell me what to buy.');
	await form.getByRole('button', { name: 'Create routine' }).tap();
	await expect.poll(async () => (await routines(account)).map((one) => one.name)).toContain('Restock milk');

	expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
	await context.close();
});

const slowly = (page: Page, when: (url: URL) => boolean, ms: number) =>
	page.route(
		(url) => url.pathname === '/schedule/__data.json' && when(url),
		async (route) => {
			await new Promise((resolve) => setTimeout(resolve, ms));
			await route.continue().catch(() => {});
		},
	);

test('on a phone, a job opens even when the last one is still closing', async ({ browser }) => {
	const account = await createAccount();
	for (const name of ['Morning sales', 'Evening sales']) {
		const { id } = await make(account, name);
		await finishRun(id, { status: 'done', summary: `${name} are in.`, hoursAgo: 0 });
	}
	const context = await browser.newContext(PHONE);
	await signInAs(context, account);
	const page = await context.newPage();
	await page.goto('/schedule', { waitUntil: 'networkidle' });
	await slowly(page, (url) => !url.searchParams.has('open'), 2_000);

	const open = (name: string) => page.getByRole('button', { name: new RegExp(`^${name}, .*Done$`) }).tap();
	const close = (name: string) => panel(page, name).getByRole('button', { name: 'Close' }).first().tap();
	await open('Morning sales');
	await close('Morning sales');
	await open('Evening sales');
	await expect(panel(page, 'Evening sales').getByText('Evening sales are in.')).toBeVisible();
	await close('Evening sales');
	await open('Evening sales');
	await expect(panel(page, 'Evening sales').getByText('Evening sales are in.')).toBeVisible();
	await context.close();
});

test('a job opens while another one is at work', async ({ page, context }) => {
	const account = await createAccount();
	const { id } = await make(account, 'Morning sales');
	await finishRun(id, { status: 'running', hoursAgo: 0 });
	await signInAs(context, account);
	await page.goto('/schedule', { waitUntil: 'networkidle' });
	await slowly(page, (url) => url.searchParams.has('open'), 4_000);
	await page.getByRole('button', { name: /^Morning sales, / }).first().click();
	await expect(panel(page, 'Morning sales')).toBeVisible({ timeout: 8_000 });
});
