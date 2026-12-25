import { expect, test } from '../support/test';
import { api, createAccount, newEmail, signInAs, type Account } from './support/accounts';
import { openSettings, row } from './support/settings';

type Orgs = { orgs: { id: string; name: string }[]; project_org_id: string | null };
type Detail = { members: { name: string; role: string }[]; invites: { code: string; email: string }[] };
const json = async <T>(response: Promise<Response>) => (await response).json() as Promise<T>;
const orgsOf = (account: Account) => json<Orgs>(api(account, '/api/orgs'));
const detailOf = (account: Account, id: string) => json<Detail>(api(account, `/api/orgs/${id}`));

test('an owner invites, takes an invite back, changes a role and removes someone', async ({ page, context }) => {
	const [owner, siti] = [await createAccount(), await createAccount()];
	const [kopi] = (await orgsOf(owner)).orgs;
	await signInAs(context, owner);
	await openSettings(page, `workspaces/${kopi.id}`);
	const field = page.getByRole('textbox', { name: 'Invite people' });
	await field.fill('nope');
	await page.getByRole('button', { name: 'Send invite' }).click();
	await expect(page.getByText('Check these addresses: nope')).toBeVisible();

	const stranger = newEmail('stranger');
	await field.fill(`${siti.email}, ${stranger}`);
	await page.getByLabel('Their role').selectOption('admin');
	await page.getByRole('button', { name: 'Send invite' }).click();
	await expect(page.getByText('2 invites sent')).toBeVisible();
	await page.getByRole('button', { name: `Revoke the invite to ${stranger}` }).click();
	await expect(row(page, stranger)).toHaveCount(0);

	const { code } = (await detailOf(owner, kopi.id)).invites.find((one) => one.email === siti.email)!;
	expect((await api(siti, `/api/invites/${code}/accept`, { method: 'POST' })).ok).toBe(true);
	await openSettings(page, `workspaces/${kopi.id}`);
	const { name } = (await detailOf(owner, kopi.id)).members.find((one) => one.role === 'admin')!;
	await page.getByRole('combobox', { name: `${name}’s role` }).selectOption('member');
	await expect.poll(async () => (await detailOf(owner, kopi.id)).members.find((one) => one.name === name)?.role).toBe('member');
	await page.getByRole('button', { name: `Remove ${name}` }).click();
	await page.getByRole('dialog', { name: `Remove ${name}?` }).getByRole('button', { name: 'Remove' }).click();
	await expect.poll(async () => (await detailOf(owner, kopi.id)).members.length).toBe(1);

	await page.getByRole('tab', { name: 'General' }).click();
	await expect(page.getByRole('button', { name: 'Leave' })).toBeDisabled();
});

test('a member sees no owner tools, and leaves', async ({ page, context }) => {
	const [owner, budi] = [await createAccount({ workspace: 'Kopi Kita' }), await createAccount()];
	const [kopi] = (await orgsOf(owner)).orgs;
	const { code } = await json<{ code: string }>(api(owner, `/api/orgs/${kopi.id}/invites`, { method: 'POST', body: JSON.stringify({ email: budi.email, role: 'member' }) }));
	expect((await api(budi, `/api/invites/${code}/accept`, { method: 'POST' })).ok).toBe(true);
	await signInAs(context, budi);
	await openSettings(page, `workspaces/${kopi.id}`);
	await expect(page.getByRole('button', { name: 'Send invite' })).toHaveCount(0);
	await page.getByRole('tab', { name: 'General' }).click();
	for (const name of ['Rename', 'Close']) await expect(page.locator('.sr-row').getByRole('button', { name, exact: true })).toHaveCount(0);
	await page.getByRole('button', { name: 'Leave' }).click();
	await page.getByRole('dialog', { name: 'Leave Kopi Kita' }).getByRole('button', { name: 'Leave' }).click();
	await expect(page).toHaveURL(/\/settings\/workspaces/);
	await expect(page.getByText('You left Kopi Kita')).toBeVisible();
	expect((await orgsOf(budi)).orgs.map((org) => org.id)).not.toContain(kopi.id);
	await page.goto(`/settings/workspaces/${kopi.id}`, { waitUntil: 'networkidle' });
	await expect(page.getByText('This workspace isn’t there, or you’re not in it.').first()).toBeVisible();
});

test('a workspace is made, renamed, gets a brand kit, and is closed by typing its name', async ({ page, context }) => {
	const account = await createAccount();
	await signInAs(context, account);
	await openSettings(page, 'workspaces');
	await page.getByRole('button', { name: 'New workspace' }).click();
	const create = page.getByRole('dialog', { name: 'Create a workspace' });
	await create.getByLabel('Name').fill('Kopi Kita');
	await create.getByRole('button', { name: 'Create' }).click();
	await expect(page.getByRole('combobox', { name: 'Workspaces' }).locator('option:checked')).toHaveText('Kopi Kita');

	await page.getByRole('tab', { name: 'Brand kit' }).click();
	await page.getByRole('button', { name: 'New brand kit' }).click();
	const kit = page.getByRole('dialog', { name: 'New brand kit' });
	await kit.getByLabel('Name', { exact: true }).fill('Kedai Senja');
	await kit.getByLabel('Accent hex code').fill('c2410c');
	await kit.getByLabel('Heading font').fill('Fraunces');
	await expect(kit.getByRole('figure', { name: 'Preview' }).getByText('Kedai Senja')).toHaveCSS('font-family', /Fraunces/);
	await kit.getByText('More options').click();
	await expect(kit.getByLabel('Surface hex code')).toBeVisible();
	await kit.getByRole('button', { name: 'Save' }).click();
	await expect(row(page, 'Kedai Senja')).toContainText('In use');

	await page.getByRole('tab', { name: 'General' }).click();
	await page.getByRole('button', { name: 'Rename' }).click();
	const rename = page.getByRole('dialog', { name: 'Rename the workspace' });
	await rename.getByLabel('Name').fill('Kopi Senja');
	await rename.getByRole('button', { name: 'Save' }).click();
	await expect(page.getByRole('combobox', { name: 'Workspaces' }).locator('option:checked')).toHaveText('Kopi Senja');

	await row(page, 'Close workspace').getByRole('button', { name: 'Close' }).click();
	const close = page.getByRole('dialog', { name: 'Close Kopi Senja?' });
	await expect(close.getByRole('button', { name: 'Close', exact: true }).last()).toBeDisabled();
	await close.getByRole('textbox').fill('Kopi Senja');
	await close.getByRole('button', { name: 'Close', exact: true }).last().click();
	await expect(page).toHaveURL(/\/settings\/workspaces/);
	await expect.poll(async () => (await orgsOf(account)).orgs.map((org) => org.name)).not.toContain('Kopi Senja');
});
