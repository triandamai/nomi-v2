import { get } from 'node:http';
import { expect, test } from './support/test';

const ORIGIN = 'http://localhost:4175';
const PROJECT = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const LOADS = 12_000;

test.beforeEach(async ({ context }) => {
	await context.addCookies([{ name: 'access_token', value: 'e2e-shared-sandbox-token', url: ORIGIN }]);
});

test('a link that asks for this device opens the running sandbox everyone shares', async ({ page }) => {
	await page.goto(`/projects/${PROJECT}?run=device`);
	await expect(page).toHaveURL(`${ORIGIN}/projects/${PROJECT}`);
	await expect(page.frameLocator('iframe').getByRole('heading', { name: 'The shared app' })).toBeVisible({ timeout: LOADS });
	expect(await page.evaluate(() => crossOriginIsolated)).toBe(false);
	if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/shared.png` });
});

test('a page left isolated by an app that ran in the browser loads again and shows the sandbox', async ({ page }) => {
	let documents = 0;
	await page.route(`${ORIGIN}/projects/${PROJECT}`, async (route) => {
		if (route.request().resourceType() !== 'document') return route.fallback();
		documents += 1;
		if (documents > 1) return route.fallback();
		const body = await new Promise<string>((done, failed) =>
			get(route.request().url(), { headers: { accept: 'text/html', cookie: 'access_token=e2e-shared-sandbox-token' }, maxHeaderSize: 262_144 }, async (answer) => done((await answer.setEncoding('utf8').toArray()).join(''))).on('error', failed),
		);
		await route.fulfill({ body, contentType: 'text/html', headers: { 'cross-origin-opener-policy': 'same-origin', 'cross-origin-embedder-policy': 'credentialless' } });
	});
	await page.goto(`/projects/${PROJECT}`);
	await expect.poll(() => documents, { timeout: LOADS }).toBe(2);
	await expect(page.frameLocator('iframe').getByRole('heading', { name: 'The shared app' })).toBeVisible({ timeout: LOADS });
	expect(documents).toBe(2);
});
