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
	await email.fill('budi@warungkopi.id');

	await page.getByRole('button', { name: 'Halaman sebelumnya' }).click();
	await expect(page.getByText('Halaman 7–8 dari 10')).toBeVisible();
});
