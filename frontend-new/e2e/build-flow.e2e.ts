import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { pickTheme } from './backend/support/profile';
import { expect, test, type BrowserContext, type Page } from './support/test';

const BASE_URL = 'http://localhost:4175';
const WEB_PROJECT_ID = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const WEB_SESSION_ID = 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb';
const DECK_PROJECT_ID = 'cccccccc-cccc-4ccc-8ccc-cccccccccccc';
const VIDEO_PROJECT_ID = 'eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee';
const PIXEL_PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64');
const PHONE_UA =
	'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';

async function signIn(context: BrowserContext, theme: 'dark' | 'light' = 'dark') {
	await context.addCookies([
		{ name: 'access_token', value: 'e2e-token', url: BASE_URL },
		{ name: 'nm_theme', value: theme, url: BASE_URL },
		{ name: 'PARAGLIDE_LOCALE', value: 'en', url: BASE_URL },
	]);
}

async function setTheme(context: BrowserContext, page: Page, theme: 'dark' | 'light') {
	await context.addCookies([{ name: 'nm_theme', value: theme, url: BASE_URL }]);
	await page.evaluate((next) => {
		const root = document.querySelector('[data-nv-root]');
		if (root) root.setAttribute('data-theme', next);
		document.documentElement.setAttribute('data-theme', next);
	}, theme);
	await page.waitForTimeout(120);
}

async function waitSettled(page: Page) {
	await page.waitForLoadState('networkidle').catch(() => {});
	const busy = page.locator('[aria-busy="true"]');
	if ((await busy.count()) > 0) {
		await expect(busy.first()).not.toBeVisible({ timeout: 3_000 }).catch(() => {});
	}
	await page.waitForTimeout(300);
}

async function capture(page: Page, name: string) {
	const dir = process.env.SHOT_DIR;
	if (!dir) return;
	mkdirSync(dir, { recursive: true });
	await page.screenshot({ path: join(dir, name), fullPage: false });
}

async function expectNoOverflow(page: Page) {
	const metrics = await page.evaluate(() => ({
		scrollWidth: document.documentElement.scrollWidth,
		innerWidth: window.innerWidth,
	}));
	expect(metrics.scrollWidth).toBeLessThanOrEqual(metrics.innerWidth);
}

async function closeActiveTool(page: Page) {
	const closeBtn = page.getByRole('button', { name: 'Close', exact: true }).first();
	if (await closeBtn.isVisible().catch(() => false)) {
		await closeBtn.click();
		return;
	}
	const dialog = page.getByRole('dialog').first();
	if (await dialog.isVisible().catch(() => false)) {
		await page.keyboard.press('Escape');
	}
}

async function openTool(page: Page, label: string) {
	const rail = page.getByRole('navigation', { name: 'Project tools' });
	await expect(rail).toBeVisible();
	const escaped = label.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	const btn = rail.getByRole('button', { name: new RegExp(`^${escaped}(?:\\s+\\d+)?$`) });
	if ((await btn.getAttribute('aria-pressed')) !== 'true') {
		await btn.click();
	}
}

test.describe('Build Flow E2E (Desktop 1280×800)', () => {
	test.use({ viewport: { width: 1280, height: 800 } });

	test('Typing a page into the preview address opens it, and the address follows the app', async ({ page, context }) => {
		await signIn(context);
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		const address = page.getByRole('textbox', { name: 'Page address' });
		await expect(address).toHaveValue('/');
		await address.click();
		await address.fill('menu/kopi?ukuran=besar');
		const opened = page.waitForResponse((res) => /\/preview\/~[^/]+\/menu\/kopi\?ukuran=besar$/.test(res.url()));
		await address.press('Enter');
		expect((await opened).ok()).toBe(true);
		await expect(address).toHaveValue('/menu/kopi?ukuran=besar');
		await capture(page, 'preview-address.png');
	});

	test('Code is coloured by a worker in the browser, in chat and in the Code view', async ({ page, context }) => {
		await signIn(context);
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		const sent = await page.request.get(`/projects/${WEB_PROJECT_ID}/file?path=src/App.svelte&plain=1`);
		expect(await sent.json()).not.toHaveProperty('lines');
		await page.getByRole('radio', { name: 'Code' }).click();
		await page.getByRole('button', { name: /App\.svelte/ }).first().click();
		await expect(page.locator('.cb-tok[data-token="keyword"]').first()).toBeVisible();
		expect(page.workers().map((worker) => worker.url()).some((url) => url.includes('colour.worker'))).toBe(true);
		const composer = page.getByRole('textbox', { name: /message|describe|ask/i }).first();
		await composer.fill('Total\n```ts\nconst total: number = 76000;\n```');
		await composer.press('Enter');
		await expect(page.locator('main, body').first()).toContainText('const total: number = 76000;');
		await page.reload({ waitUntil: 'networkidle' });
		const block = page.locator('pre[data-lang="ts"]').last();
		await expect(block).toContainText('const total: number = 76000;');
		await expect(block.locator('span[style*="--shiki-dark"]').first()).toBeVisible();
		await capture(page, 'code-coloured.png');
	});

	test('Hosting sits below Database and maps the app, its Relay and the functions, on a computer and a phone', async ({ page, context }) => {
		await signIn(context, 'dark');
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		const tools = page.getByRole('navigation', { name: 'Project tools' });
		const labels = await tools.getByRole('button').allInnerTexts();
		const database = labels.findIndex((label) => label.trim() === 'Database');
		expect(labels[database + 1].trim()).toBe('Hosting');
		await openTool(page, 'Hosting');
		const map = page.getByRole('region', { name: 'Where your app runs' });
		await expect(map.getByRole('listitem')).toHaveCount(3);
		await expect(map.getByRole('link', { name: 'warung-kopi-menu.apps.nomi.build' })).toBeVisible();
		await expect(map.getByText('Jakarta')).toHaveCount(3);
		await expect(map.getByText('place-order')).toBeVisible();
		await expectNoOverflow(page);

		await page.setViewportSize({ width: 390, height: 844 });
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await page.getByRole('button', { name: 'Project options' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Hosting' }).click();
		const sheet = page.getByRole('dialog', { name: 'Hosting' });
		await expect(sheet.getByRole('listitem')).toHaveCount(3);
		await expectNoOverflow(page);
	});

	test('Branding opens with what is saved, keeps typing through an upload, and saves it', async ({ page, context }) => {
		await signIn(context);
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await openTool(page, 'Branding');
		const panel = page.getByRole('region', { name: 'Branding' });
		const image = { name: 'logo.png', mimeType: 'image/png', buffer: PIXEL_PNG };
		const projectReloaded = () => page.waitForResponse((res) => res.url().includes('/__data.json') && res.ok());

		const title = panel.getByRole('textbox', { name: 'Tab title' });
		await expect(title).toHaveValue('Warung Kopi Bu Siti — Daily Menu');
		await title.fill('Warung Kopi Bu Siti — Menu Harian');
		await Promise.all([projectReloaded(), panel.locator('input[type="file"]').setInputFiles(image)]);
		await expect(panel.getByRole('button', { name: 'Remove icon' })).toBeVisible();
		await waitSettled(page);
		await expect(title).toHaveValue('Warung Kopi Bu Siti — Menu Harian');

		await panel.getByRole('tab', { name: 'Social media' }).click();
		const linkTitle = panel.getByRole('textbox', { name: 'Link title' });
		await linkTitle.fill('Pesan kopi dari meja');
		await Promise.all([projectReloaded(), panel.locator('input[type="file"]').setInputFiles(image)]);
		await waitSettled(page);
		await expect(linkTitle).toHaveValue('Pesan kopi dari meja');

		await panel.getByRole('button', { name: 'Save branding' }).click();
		await expect(page.getByText('Branding saved — publish to update your live app')).toBeVisible();
		await page.reload({ waitUntil: 'networkidle' });
		await openTool(page, 'Branding');
		await expect(title).toHaveValue('Warung Kopi Bu Siti — Menu Harian');
		await expect(panel.getByRole('button', { name: 'Remove icon' })).toBeVisible();
		await panel.getByRole('tab', { name: 'Social media' }).click();
		await expect(linkTitle).toHaveValue('Pesan kopi dari meja');
	});

	test('Home → Apps Hub → filter/search → create app → lands in Build Workspace', async ({ page, context }) => {
		await signIn(context, 'dark');
		await page.goto('/');
		await expect(page.getByRole('navigation', { name: 'Workspace navigation' })).toBeVisible();

		await page.goto('/projects', { waitUntil: 'networkidle' });
		await expect(page.getByRole('article', { name: 'warung-kopi-menu' })).toBeVisible();
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-apps.png');

		const root = page.locator('[data-nv-root]').first();
		await expect(root).toHaveAttribute('data-theme', 'dark');
		const [toLightResponse] = await Promise.all([
			page.waitForResponse((res) => res.url().endsWith('/preferences') && res.request().method() === 'PUT'),
			pickTheme(page, 'Light'),
		]);
		expect(toLightResponse.status()).toBe(204);
		await expect(root).toHaveAttribute('data-theme', 'light');
		await expect(page.getByText(/Couldn['’]t save the theme/i)).toHaveCount(0);

		await page.reload({ waitUntil: 'networkidle' });
		await expect(page.getByRole('article', { name: 'warung-kopi-menu' })).toBeVisible();
		await expect(root).toHaveAttribute('data-theme', 'light');

		const [toDarkResponse] = await Promise.all([
			page.waitForResponse((res) => res.url().endsWith('/preferences') && res.request().method() === 'PUT'),
			pickTheme(page, 'Dark'),
		]);
		expect(toDarkResponse.status()).toBe(204);
		await expect(root).toHaveAttribute('data-theme', 'dark');
		await expect(page.getByText(/Couldn['’]t save the theme/i)).toHaveCount(0);

		await setTheme(context, page, 'light');
		await capture(page, 'desktop-light-apps.png');
		await setTheme(context, page, 'dark');

		const liveFilter = page.getByRole('radio', { name: /^Live/i }).or(page.getByRole('button', { name: /Live/i })).first();
		if (await liveFilter.isVisible()) {
			await liveFilter.click();
			await expect(page.getByRole('article')).toHaveCount(2);
		}
		const attentionFilter = page.getByRole('radio', { name: /^Needs attention/i }).first();
		if (await attentionFilter.isVisible()) {
			await attentionFilter.click();
			await expect(page.getByRole('article', { name: 'warung-kopi-menu' })).toBeVisible();
		}
		const allFilter = page.getByRole('radio', { name: /^All/i }).or(page.getByRole('button', { name: /All/i })).first();
		if (await allFilter.isVisible()) {
			await allFilter.click();
		}

		const searchBox = page.getByRole('searchbox', { name: /Search projects/i }).or(page.getByPlaceholder(/Search projects/i)).first();
		if (await searchBox.isVisible()) {
			await searchBox.fill('pitch');
			await expect(page.getByRole('article', { name: 'warung-kopi-pitch' })).toBeVisible();
			await searchBox.fill('');
		}

		const composer = page
			.getByRole('textbox', { name: /Describe an app to build/i })
			.or(page.getByPlaceholder(/Describe an app to build/i))
			.first();
		if (!(await composer.isVisible().catch(() => false))) {
			const createBtn = page.getByRole('button', { name: /Create new app/i }).first();
			await expect(createBtn).toBeVisible();
			await createBtn.click();
		}
		await expect(composer).toBeVisible();
		await composer.fill('Build a bakery pre-order page with daily stock counts');
		const startBtn = page.getByRole('button', { name: /Start building/i }).first();
		await startBtn.click();
		await expect(page).toHaveURL(/\/projects\/[0-9a-f-]+$/);
		await expectNoOverflow(page);
	});

	test('Web App workspace covers chat, preview, design, code edit/save, console, ops tools, share, publish, export in dark & light', async ({
		page,
		context,
	}) => {
		await signIn(context, 'dark');
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await page.waitForTimeout(250);
		await expect(page.getByRole('navigation', { name: 'Project tools' })).toBeVisible();
		const chatRegion = page.getByRole('region', { name: 'Chat' });
		const chatInput = chatRegion.getByRole('textbox', { name: 'Message' });
		await expect(chatInput).toBeVisible();
		await expectNoOverflow(page);

		await expect(async () => {
			await chatInput.fill('Add a morning coffee combo banner');
			await expect(chatRegion.getByRole('button', { name: 'Send' })).toBeEnabled({ timeout: 1_000 });
		}).toPass();
		await chatRegion.getByRole('button', { name: 'Send' }).click();
		await expect(chatRegion.getByText('Add a morning coffee combo banner')).toBeVisible();

		await setTheme(context, page, 'light');
		await capture(page, 'desktop-light-workspace-preview.png');
		await setTheme(context, page, 'dark');
		await capture(page, 'desktop-dark-workspace-preview.png');

		const viewSwitch = page.getByRole('tablist', { name: 'View' }).or(page.getByRole('radiogroup', { name: 'View' })).first();
		for (const deviceLabel of ['Tablet', 'Phone', 'Desktop']) {
			const deviceBtn = page.getByRole('button', { name: deviceLabel, exact: true }).or(page.getByRole('radio', { name: deviceLabel, exact: true })).first();
			if (await deviceBtn.isVisible().catch(() => false)) {
				await deviceBtn.click();
				await expectNoOverflow(page);
			}
		}

		const designTab = viewSwitch.getByRole('tab', { name: 'Design' }).or(viewSwitch.getByRole('radio', { name: 'Design' })).first();
		await designTab.click();
		await waitSettled(page);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-workspace-design.png');

		const codeTab = viewSwitch.getByRole('tab', { name: 'Code' }).or(viewSwitch.getByRole('radio', { name: 'Code' })).first();
		await codeTab.click();
		await expect(page.getByText('index.html').first()).toBeVisible();
		await waitSettled(page);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-workspace-code.png');

		const appFile = page.getByRole('button', { name: /App\.svelte/i }).or(page.getByText('src/App.svelte')).first();
		if (await appFile.isVisible().catch(() => false)) {
			await appFile.click();
		}
		const editor = page.locator('textarea.cb-editor, textarea[aria-label*="Code"], textarea[aria-label*="Edit"]').first();
		if (await editor.isVisible().catch(() => false)) {
			const before = await editor.inputValue();
			await editor.fill(`${before}\n`);
			const saveBtn = page.getByRole('button', { name: /^Save$/i }).first();
			if (await saveBtn.isEnabled().catch(() => false)) {
				await saveBtn.click();
			}
		}

		const consoleBtn = page.getByRole('button', { name: 'Toggle console' }).first();
		if (await consoleBtn.isVisible().catch(() => false)) {
			await consoleBtn.click();
			await waitSettled(page);
			await expectNoOverflow(page);
			await capture(page, 'desktop-dark-workspace-console.png');
		}

		await openTool(page, 'Database');
		await expect(
			page
				.getByRole('region', { name: 'Database' })
				.or(page.getByRole('dialog', { name: 'Database' }))
				.or(page.getByRole('button', { name: /menu_items/ }))
				.first(),
		).toBeVisible();
		await waitSettled(page);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-workspace-database.png');

		await openTool(page, 'Deployments');
		await expect(page.getByRole('dialog', { name: 'Deployments' }).or(page.getByText('Deploy #3')).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-deployments.png');

		await openTool(page, 'Issues');
		await expect(page.getByRole('dialog', { name: 'Issues' }).or(page.getByText('Backlog')).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-issues.png');

		await expect(page.getByRole('navigation', { name: 'Project tools' }).getByRole('button', { name: 'Monitor' })).toHaveCount(0);

		await openTool(page, 'Analytics');
		await expect(page.getByRole('region', { name: 'Analytics' }).or(page.getByRole('dialog', { name: 'Analytics' })).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-analytics.png');

		await openTool(page, 'Domain');
		await expect(page.getByRole('region', { name: 'Domain' }).or(page.getByText('menu.kopikita.id')).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-domain.png');

		await openTool(page, 'Secrets');
		await expect(page.getByRole('region', { name: 'Secrets' }).or(page.getByText('QRIS_KEY')).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-secrets.png');

		await openTool(page, 'App Settings');
		await expect(page.getByRole('region', { name: /Settings/i }).or(page.getByRole('heading', { name: /Settings/i })).first()).toBeVisible();
		await waitSettled(page);
		await capture(page, 'desktop-dark-workspace-settings.png');

		await openTool(page, 'Preview');
		const shareBtn = page.getByRole('button', { name: 'Share', exact: true }).first();
		await shareBtn.click();
		const shareDialog = page.getByRole('dialog');
		await expect(shareDialog).toBeVisible();
		await expect(shareDialog.getByText('WhatsApp')).toBeVisible();
		await expect(shareDialog.getByText('Telegram')).toBeVisible();
		await page.waitForTimeout(250);
		await capture(page, 'desktop-dark-share-dialog.png');
		await shareDialog.getByRole('button', { name: 'Done' }).click();

		const exportBtn = page.getByRole('button', { name: 'Export repo' }).first();
		await exportBtn.click();
		const exportDialog = page.getByRole('dialog');
		await expect(exportDialog).toBeVisible();
		await page.waitForTimeout(250);
		await capture(page, 'desktop-dark-export-dialog.png');
		await page.keyboard.press('Escape');

		const publishBtn = page.getByRole('button', { name: /Publish/i }).first();
		if (await publishBtn.isVisible().catch(() => false)) {
			await publishBtn.click();
			await page.waitForTimeout(250);
			await capture(page, 'desktop-dark-publish-dialog.png');
			await page.keyboard.press('Escape');
		}

		await expectNoOverflow(page);
	});

	test('Deck Studio (BUILD-03), Video Studio (BUILD-04), and Standalone Sora Design (BUILD-02)', async ({ page, context }) => {
		await signIn(context, 'dark');

		await page.goto(`/projects/${DECK_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await expect(page.getByRole('heading', { level: 1, name: 'warung-kopi-pitch' })).toBeVisible();
		await expect(page.getByRole('navigation', { name: 'Slides' })).toBeVisible();
		await page.waitForTimeout(1100);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-deck.png');

		await setTheme(context, page, 'light');
		await capture(page, 'desktop-light-deck.png');
		await setTheme(context, page, 'dark');

		await page.goto(`/projects/${VIDEO_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await expect(page.getByRole('heading', { level: 1, name: 'warung-kopi-reel' })).toBeVisible();
		await expect(page.getByRole('navigation', { name: 'Scenes' })).toBeVisible();
		await expect(page.getByRole('button', { name: 'Export MP4' })).toBeVisible();
		await page.waitForTimeout(1100);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-video.png');

		await setTheme(context, page, 'light');
		await capture(page, 'desktop-light-video.png');
		await setTheme(context, page, 'dark');

		await page.goto(`/chat/${WEB_SESSION_ID}/design?project=${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await expect(page.locator('.ds-page[data-nv-root]').first()).toBeVisible();
		await page.waitForTimeout(400);
		await expectNoOverflow(page);
		await capture(page, 'desktop-dark-sora-design.png');

		const backLink = page.getByRole('link', { name: 'Back to the chat' }).first();
		await expect(backLink).toHaveAttribute('href', `/projects/${WEB_PROJECT_ID}`);
		await setTheme(context, page, 'light');
		await capture(page, 'desktop-light-sora-design.png');
		await backLink.click();
		await expect(page).toHaveURL(new RegExp(`/projects/${WEB_PROJECT_ID}$`));
	});
});

test.describe('Build Flow E2E (Tablet 820×1180)', () => {
	test.use({ viewport: { width: 820, height: 1180 } });

	test('starts with collapsed rail, opens overlay sidebar, closes via backdrop, and exposes tools trigger', async ({
		page,
		context,
	}) => {
		await signIn(context, 'dark');
		await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await page.waitForTimeout(300);
		await expectNoOverflow(page);
		await capture(page, 'tablet-dark-workspace-rail.png');

		const toolsRail = page.getByRole('navigation', { name: 'Project tools' });
		if (await toolsRail.isVisible().catch(() => false)) {
			await toolsRail.getByRole('button', { name: 'Deployments' }).click();
			await expectNoOverflow(page);
			await capture(page, 'tablet-dark-workspace-tools.png');
			await page.keyboard.press('Escape');
		}

		const sidebarToggle = page
			.getByRole('button', { name: /Open sidebar|Show sidebar|Workspace navigation|Menu/i })
			.first();
		if (await sidebarToggle.isVisible().catch(() => false)) {
			await sidebarToggle.click();
			await page.waitForTimeout(250);
			await setTheme(context, page, 'light');
			await capture(page, 'tablet-light-workspace-sidebar.png');
			await page.mouse.click(780, 400);
			await page.waitForTimeout(250);
			await capture(page, 'tablet-light-workspace-rail.png');
		} else {
			await setTheme(context, page, 'light');
			await capture(page, 'tablet-light-workspace-rail.png');
		}

		await expectNoOverflow(page);

		await page.goto(`/chat/${WEB_SESSION_ID}/design?project=${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
		await expect(page.locator('.ds-page[data-nv-root]').first()).toBeVisible();
		await page.waitForTimeout(300);
		await expectNoOverflow(page);
		await capture(page, 'tablet-light-sora-design.png');
	});
});

for (const width of [390, 320]) {
	test.describe(`Build Flow E2E (Mobile ${width}×844)`, () => {
		test.use({
			viewport: { width, height: 844 },
			userAgent: PHONE_UA,
			hasTouch: true,
		});

		test(`mobile build bar, chat/preview toggle, tools sheet, share sheet clipping check, and code view at ${width}px`, async ({
			page,
			context,
		}) => {
			await signIn(context, width === 390 ? 'light' : 'dark');
			await page.goto('/projects', { waitUntil: 'networkidle' });
			await page.waitForTimeout(300);
			await expect(page.getByRole('navigation', { name: 'Mobile navigation' })).toHaveCount(0);
			await expect(page.getByRole('button', { name: /Open navigation|Menu/i }).first()).toBeVisible();
			await expectNoOverflow(page);
			await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-apps.png`);

			await page.goto(`/projects/${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
			await page.waitForTimeout(300);
			await expectNoOverflow(page);
			await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-workspace.png`);

			const switcher = page.getByRole('radiogroup', { name: 'Chat or preview' });
			await expect(switcher).toBeVisible();
			const chatRadio = switcher.getByRole('radio', { name: /Chat/i });
			const previewRadio = switcher.getByRole('radio', { name: /Preview/i });
			await expect(async () => {
				await chatRadio.click();
				await expect(chatRadio).toHaveAttribute('aria-checked', 'true', { timeout: 1_000 });
			}).toPass();
			await expectNoOverflow(page);

			await expect(async () => {
				await previewRadio.click();
				await expect(previewRadio).toHaveAttribute('aria-checked', 'true', { timeout: 1_000 });
			}).toPass();
			await expectNoOverflow(page);

			const optionsBtn = page.getByRole('button', { name: 'Project options' }).first();
			await expect(optionsBtn).toBeVisible();
			await optionsBtn.click();
			const sheet = page.getByRole('dialog');
			await expect(sheet).toBeVisible();
			await expectNoOverflow(page);
			await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-tools-sheet.png`);

			const shareAction = sheet.getByRole('button', { name: /Share/i }).first();
			if (await shareAction.isVisible().catch(() => false)) {
				await shareAction.click();
				const shareDialog = page.getByRole('dialog');
				await expect(shareDialog).toBeVisible();
				const whatsapp = shareDialog.getByRole('link', { name: 'WhatsApp', exact: true });
				const telegram = shareDialog.getByRole('link', { name: 'Telegram', exact: true });
				const xLink = shareDialog.getByRole('link', { name: 'X', exact: true });
				const mailLink = shareDialog.getByRole('link', { name: 'Mail', exact: true });
				const doneBtn = shareDialog.getByRole('button', { name: 'Done' }).first();
				await expect(whatsapp).toBeVisible();
				await expect(telegram).toBeVisible();
				await expect(xLink).toBeVisible();
				await expect(mailLink).toBeVisible();
				await expect(doneBtn).toBeVisible();
				await page.waitForTimeout(400);

				const doneBox = await doneBtn.boundingBox();
				expect(doneBox).not.toBeNull();
				for (const target of [whatsapp, telegram, xLink, mailLink]) {
					const box = await target.boundingBox();
					expect(box).not.toBeNull();
					if (box && doneBox) {
						expect(box.y + box.height).toBeLessThanOrEqual(doneBox.y + 4);
						expect(box.x).toBeGreaterThanOrEqual(0);
						expect(box.x + box.width).toBeLessThanOrEqual(width + 2);
					}
				}

				await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-share-sheet.png`);
				await doneBtn.click();
			} else {
				await page.keyboard.press('Escape');
			}

			await optionsBtn.click();
			const codeRow = page.getByRole('dialog').getByRole('button', { name: /Code/i }).first();
			if (await codeRow.isVisible().catch(() => false)) {
				await codeRow.click();
				await expect(page.getByRole('heading', { name: 'Code' }).or(page.getByRole('list', { name: 'Code' })).first()).toBeVisible();
				await expectNoOverflow(page);
				await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-code.png`);
			}

			await page.goto(`/chat/${WEB_SESSION_ID}/design?project=${WEB_PROJECT_ID}`, { waitUntil: 'networkidle' });
			await page.waitForTimeout(300);
			await expect(page.locator('.ds-page[data-nv-root]').first()).toBeVisible();
			const soraSwitcher = page.getByTestId('mobile-pane-switcher');
			await expect(soraSwitcher).toBeVisible();
			await expect(soraSwitcher.getByRole('radio', { name: 'Canvas' })).toBeVisible();
			await expect(soraSwitcher.getByRole('radio', { name: 'Sora' })).toBeVisible();
			await expectNoOverflow(page);
			await capture(page, `mobile${width}-${width === 390 ? 'light' : 'dark'}-sora-design.png`);
		});
	});
}
