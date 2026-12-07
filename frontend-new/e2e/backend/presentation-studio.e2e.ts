import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedDesignVersion } from './support/seed';

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true });

const slide = (title: string, notes: string) => `<section class="slide"><h1>${title}</h1><aside class="notes">${notes}</aside></section>`;
const DECK = `<!doctype html><html><head><title>Pitch deck</title></head><body>
${slide('Es Kopi Cekek', 'Open with the queue at 06:30.')}
${slide('Read from the queue', 'Point at the price board. People decide while they queue.')}
${slide('Rp 18.000 a cup', 'Close on the price and the pre-order link.')}
</body></html>`;

async function deckProject() {
	const account = await createAccount();
	const orgs = (await (await api(account, '/api/orgs')).json()) as { orgs: { id: string }[]; project_org_id: string | null };
	const made = (await (await api(account, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: orgs.project_org_id ?? orgs.orgs[0].id, kind: 'presentation' }) })).json()) as { project_id: string; session_id: string };
	await seedDesignVersion(made.session_id, account.email, { kind: 'deck', title: 'Pitch deck', files: [{ path: 'index.html', type: 'text/html; charset=utf-8', content: DECK }] });
	return { account, ...made };
}

test('a deck on a phone is the pen’s screen: back, title, the slide, its strip and notes, and the actions', async ({ page, context }) => {
	const { account, project_id } = await deckProject();
	await signInAs(context, account);
	await page.goto(`/projects/${project_id}`, { waitUntil: 'networkidle' });

	await expect(page.getByRole('navigation', { name: 'Main' })).toHaveCount(0);
	await expect(page.getByRole('link', { name: 'Projects' })).toHaveAttribute('href', '/projects');
	await expect(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
	await expect(page.getByText('3 slides · version 1')).toBeVisible();
	await expect(page.getByRole('complementary', { name: 'Sora' })).toHaveCount(0);

	const stage = page.locator('iframe[title^="Slide "]').first();
	const box = (await stage.boundingBox())!;
	expect(Math.round(box.x)).toBe(16);
	expect(Math.round(box.width)).toBe(358);
	expect(Math.round(box.height)).toBe(201);

	const notes = page.getByRole('region', { name: 'Speaker notes' });
	await expect(page.getByText('1 / 3')).toBeVisible();
	await expect(notes).toContainText('Open with the queue at 06:30.');
	await page.getByRole('button', { name: 'Next slide' }).click();
	await expect(page.getByText('2 / 3')).toBeVisible();
	await expect(notes).toContainText('Point at the price board.');

	const strip = page.getByRole('navigation', { name: 'Slides' });
	await strip.getByRole('button', { name: /^Slide 3:/ }).click();
	await expect(page.getByText('3 / 3')).toBeVisible();
	await expect(notes).toContainText('Close on the price');

	const centre = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
	await page.mouse.move(centre.x - 80, centre.y);
	await page.mouse.down();
	await page.mouse.move(centre.x + 80, centre.y, { steps: 6 });
	await page.mouse.up();
	await expect(page.getByText('2 / 3')).toBeVisible();

	await expect(page.getByRole('link', { name: 'Present' })).toBeVisible();
	await page.getByRole('button', { name: 'Export' }).click();
	const sheet = page.getByRole('dialog', { name: 'Export version 1' });
	await expect(sheet.getByText('Pick a file type')).toBeVisible();
	await expect(sheet.getByRole('button', { name: /PDF/ })).toContainText('1 slide a page');
	await expect(sheet.getByRole('button', { name: /PowerPoint/ })).toContainText('notes kept');
	await page.keyboard.press('Escape');
	await expect(sheet).toHaveCount(0);

	await page.getByRole('button', { name: 'Approve', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Approved' })).toBeDisabled();
});

test('the ask bar opens the deck’s chat with Sora, and back returns to the deck', async ({ page, context }) => {
	const { account, project_id } = await deckProject();
	await signInAs(context, account);
	await page.goto(`/projects/${project_id}`, { waitUntil: 'networkidle' });

	await page.getByRole('button', { name: 'Ask Sora for a change…' }).click();
	await expect(page.getByRole('heading', { name: 'New project' })).toBeVisible();
	await expect(page.getByRole('textbox', { name: 'Message' })).toHaveAttribute('placeholder', 'Message Sora');
	await page.getByRole('button', { name: 'Back' }).click();
	await expect(page.getByText('3 slides · version 1')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Ask Sora for a change…' })).toBeVisible();
});
