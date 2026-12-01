import { expect, test } from './support/test';

// The public legal pages (docs/ux/work/legal) from the production server: signed out, a visitor
// reads a published document (from the backend) in either language and downloads its PDF, made on
// request; the landing's footer links them.

test('a signed-out visitor reads the Privacy Policy and its PDF downloads', async ({ page, request }) => {
	const errors: string[] = [];
	page.on('pageerror', (error) => errors.push(error.message));
	await page.goto('/legal/privasi', { waitUntil: 'networkidle' });
	await expect(page).toHaveURL(/\/legal\/privasi$/);
	await expect(page.getByRole('heading', { level: 1, name: 'Kebijakan Privasi' })).toBeVisible();
	await expect(page.getByText('Legal · Versi 1.0')).toBeVisible();

	const pdf = page.getByRole('link', { name: 'Unduh PDF' }).first();
	await expect(pdf).toHaveAttribute('href', '/legal/privasi/pdf');
	const file = await request.get('/legal/privasi/pdf');
	expect(file.status()).toBe(200);
	expect(file.headers()['content-type']).toContain('application/pdf');
	expect(file.headers()['content-disposition']).toBe('attachment; filename="privasi-v1.0-id.pdf"');
	expect((await file.body()).subarray(0, 5).toString()).toBe('%PDF-');

	await page.getByRole('navigation', { name: 'Bahasa dokumen' }).getByRole('link', { name: 'English' }).click();
	await expect(page).toHaveURL(/\/legal\/privasi\?lang=en$/);
	await expect(page.getByRole('heading', { level: 1, name: 'Privacy Policy' })).toBeVisible();
	await expect(page.getByRole('link', { name: 'Download PDF' }).first()).toHaveAttribute('href', '/legal/privasi/pdf?lang=en');
	expect(errors).toEqual([]);
});

test('the hub lists every published document, and one that isn’t published is a 404', async ({ page }) => {
	await page.goto('/legal', { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1, name: 'Dokumen legal Nomi' })).toBeVisible();
	await page.getByRole('link', { name: 'Syarat dan Ketentuan' }).first().click();
	await expect(page).toHaveURL(/\/legal\/ketentuan$/);
	expect((await page.goto('/legal/nope'))?.status()).toBe(404);
});

test('the landing’s footer links the legal pages and names the operator', async ({ page, context }) => {
	await context.addCookies([{ name: 'PARAGLIDE_LOCALE', value: 'en', url: 'http://localhost:4175' }]);
	await page.goto('/welcome', { waitUntil: 'networkidle' });
	const footer = page.getByRole('contentinfo');
	await expect(footer.getByRole('link', { name: 'Privacy Policy' })).toHaveAttribute('href', '/legal/privasi?lang=en');
	await expect(footer.getByRole('link', { name: 'All legal documents' })).toHaveAttribute('href', '/legal?lang=en');
	await expect(footer.getByText(/PT Gak Kemahalan Gak Kemurahan · NIB 2906260084705/)).toBeVisible();
});
