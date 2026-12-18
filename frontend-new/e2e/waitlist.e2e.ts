import { expect, test } from './support/test';

test.beforeEach(async ({ context }) => {
	await context.addCookies([
		{ name: 'PARAGLIDE_LOCALE', value: 'id', url: 'http://localhost:4175' },
		{ name: 'device_id', value: '00000000-0000-4000-8000-0000000be7a0', url: 'http://localhost:4175' },
	]);
});

test('a visitor at the front door gets the waiting list while the public beta is closed, and joins it', async ({ page }) => {
	const errors: string[] = [];
	page.on('pageerror', (error) => errors.push(error.message));
	await page.goto('/', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/waitlist');
	await expect(page.getByRole('heading', { level: 1, name: 'Aplikasi buat usahamu, dibikin bareng Kru Nomi.' })).toBeVisible();
	await expect(page.getByRole('link', { name: /Coba demo|Try the demo/i })).toHaveCount(0);
	await expect(page.locator('a[href*="/sign-in"]')).toHaveCount(0);
	const faq = page.locator('#faq');
	await expect(faq).toBeVisible();
	await expect(faq.locator('details')).toHaveCount(5);
	await faq.locator('summary').first().click();
	await expect(faq.locator('details').first()).toHaveAttribute('open', '');
	const hero = page.locator('.wl-hero');
	await expect(hero.getByText(/Nomi rilis 7 Feb 2027/)).toBeVisible();
	await hero.getByLabel('Email').fill('sari@mailinator.com');
	await hero.getByRole('button', { name: 'Gabung daftar tunggu' }).click();
	await expect(hero.getByText('Pakai email yang kamu cek tiap hari, bukan email sementara.')).toBeVisible();

	await hero.getByLabel('Email').fill('sari@warungkopi.id');
	await hero.getByText('Ceritain usaha kamu (opsional)').click();
	await hero.getByLabel('Usaha kamu').selectOption('umkm');
	await hero.getByLabel('Mau bikin apa? (opsional)').fill('Rekap stok gudang');
	await hero.getByRole('button', { name: 'Gabung daftar tunggu' }).click();

	await expect(page).toHaveURL('/waitlist/joined');
	await expect(page.getByRole('heading', { level: 1, name: 'Sip, kamu udah di daftar tunggu.' })).toBeVisible();
	await expect(page.getByText('sari@warungkopi.id gabung ke daftar tunggu')).toBeVisible();
	await expect(page.getByText('Kamu mau bikin “Rekap stok gudang”.', { exact: false })).toBeVisible();
	await expect(page.getByText('Nomi rilis 7 Feb 2027', { exact: false })).toBeVisible();
	await expect(page.getByRole('link', { name: 'Tambah ke kalender' })).toHaveAttribute('href', '/waitlist/launch.ics');
	await expect(page.getByRole('link', { name: 'Baca manifestonya' })).toHaveAttribute('href', '/manifesto');
	expect(errors).toEqual([]);
});

test('counting a visit stores nothing in the browser', async ({ page, context }) => {
	const event = page.waitForRequest((request) => request.url().endsWith('/waitlist/events') && request.method() === 'POST');
	await page.goto('/waitlist', { waitUntil: 'networkidle' });
	expect((await event).postDataJSON()).not.toHaveProperty('visitor_id');
	expect((await context.cookies()).map((cookie) => cookie.name).sort()).toEqual(['PARAGLIDE_LOCALE', 'device_id']);
	expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

test('places the launch video stage after how it works and moves the build screenshot above the closing email CTA', async ({ page }) => {
	await page.goto('/waitlist', { waitUntil: 'networkidle' });
	const videoRegion = page.getByRole('region', { name: 'Video rilis Nomi' });
	const buildStage = page.locator('[data-stage="build"]');
	const closingCta = page.locator('.wl-end');
	await expect(videoRegion).toBeVisible();
	await expect(buildStage).toBeVisible();
	await expect(closingCta).toBeVisible();

	const boxes = await Promise.all([
		page.locator('#wl-steps-title').boundingBox(),
		videoRegion.boundingBox(),
		page.locator('#wl-for-title').boundingBox(),
		buildStage.boundingBox(),
		closingCta.boundingBox(),
	]);
	for (const box of boxes) expect(box).not.toBeNull();
	const [steps, video, audience, build, cta] = boxes as NonNullable<(typeof boxes)[number]>[];
	expect(steps.y).toBeLessThan(video.y);
	expect(video.y).toBeLessThan(audience.y);
	expect(audience.y).toBeLessThan(build.y);
	expect(build.y).toBeLessThan(cta.y);
});

test('the welcome page sends a visitor who hasn’t joined back to the form', async ({ page }) => {
	await page.goto('/waitlist/joined', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/waitlist');
});

test('registering while the beta is closed leads to the waiting list, which says why', async ({ page }) => {
	await page.goto('/register', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/waitlist?from=register');
	await expect(page.getByText('Beta publik udah ditutup, jadi akun baru belum bisa dibikin dulu.', { exact: false })).toBeVisible();
});

test('the manifesto is a book you open, read page by page, and close with the waiting list', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	await page.goto('/manifesto', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Gua Trian. Gua bukan orang terkenal, dan Nomi juga belum.' })).toBeAttached();
	await expect(page.getByRole('heading', { level: 3, name: 'Aplikasinya punya lu.' })).toBeAttached();
	await expect(page.getByText("But we're starting anyway. This is day one.")).toBeAttached();
	await expect(page.getByRole('navigation', { name: 'Halaman' }).first().getByRole('link', { name: 'Manifesto' })).toHaveAttribute('aria-current', 'page');

	const email = page.locator('.bk-card input[type="email"]');
	const focusable = () => email.evaluate((field: HTMLInputElement) => (field.focus(), document.activeElement === field));
	expect(await focusable()).toBe(false);

	await page.getByRole('button', { name: 'Buka manifesto' }).click();
	await expect(page.getByText('Halaman 1–2 dari 10')).toBeVisible();

	for (let turn = 0; turn < 4; turn++) await page.keyboard.press('ArrowRight');
	await expect(page.getByText('Halaman 9–10 dari 10')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Halaman berikutnya' })).toBeDisabled();
	await expect(page.getByRole('heading', { level: 2, name: 'Mau ikut dari hari pertama?' })).toBeVisible();
	expect(await focusable()).toBe(true);
	await email.click();
	await page.keyboard.type('budi@warungkopi.id');
	await expect(email).toHaveValue('budi@warungkopi.id');

	await page.getByRole('button', { name: 'Halaman sebelumnya' }).click();
	await expect(page.getByText('Halaman 7–8 dari 10')).toBeVisible();
});

test('terms and privacy routes land on legal pages with PublicShell and no sign-in link while waitlist is active', async ({ page }) => {
	await page.goto('/terms', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/legal/ketentuan');
	await expect(page.locator('a[href*="/sign-in"]')).toHaveCount(0);

	await page.goto('/privacy?lang=en', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/legal/privasi?lang=en');
	await expect(page.locator('a[href*="/sign-in"]')).toHaveCount(0);
});

test('referral link shows inviter pill, verify page renders leaderboard hub, and admin manages referrals and CEO sender', async ({ page, context }) => {
	await page.goto('/?ref=ALICE123', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL('/waitlist?ref=ALICE123');
	await expect(page.getByText('Diundang oleh Alice W.')).toBeVisible();
	await expect(page.locator('input[name="ref_code"]').first()).toHaveValue('ALICE123');

	const token = 'a'.repeat(64);
	await page.goto(`/waitlist/verify/${token}`, { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Email terkonfirmasi. Kamu udah masuk daftar tunggu.' })).toBeVisible();
	await expect(page.locator('#vf-ref-url')).toHaveValue(/\/\?ref=ALICE123$/);
	await expect(page.getByText('100 juta token').first()).toBeVisible();
	await expect(page.getByText('50 juta token').first()).toBeVisible();
	await expect(page.getByText('10 juta token').first()).toBeVisible();
	await expect(page.getByText('2 juta token').first()).toBeVisible();
	await expect(page.getByText('Papan peringkat Top 10')).toBeVisible();

	await page.getByRole('button', { name: 'Ubah nama tampilan' }).click();
	await page.getByLabel('Nama di papan peringkat').fill('Warung Alice');
	await page.getByRole('button', { name: 'Simpan nama' }).click();
	await expect(page.getByText('Nama tampilan diperbarui.')).toBeVisible();

	await context.addCookies([{ name: 'access_token', value: 'e2e-admin-token', url: 'http://localhost:4175' }]);
	await page.goto('/admin/waitlist/referrals', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Papan referral' })).toBeVisible();
	await expect(page.getByText('alice@kopisenja.id')).toBeVisible();
	await expect(page.getByText('1 dibatasi IP sama')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Export CSV pemenang' })).toHaveAttribute('href', '/admin/waitlist/referrals/export.csv');

	await page.goto('/admin/waitlist/email', { waitUntil: 'networkidle' });
	await expect(page.getByLabel('Pengirim')).toBeVisible();
	await page.getByRole('button', { name: 'Pakai templat perkenalan CEO' }).click();
	await expect(page.getByLabel('Pengirim')).toHaveValue('ceo');
	await expect(page.getByLabel('Subjek')).toHaveValue('Kenalan dulu, gua Trian dari Nomi');
});
