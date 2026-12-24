import type { Page } from '@playwright/test';

export async function fromProfile(page: Page, role: 'button' | 'link', name: string) {
	await page.locator('.pm-avatar').click();
	const menu = page.getByRole('dialog', { name: 'Account' });
	await menu.getByRole(role, { name, exact: true }).click();
	await menu.waitFor({ state: 'hidden' });
}

export async function pickTheme(page: Page, name: 'System' | 'Light' | 'Dark') {
	await page.locator('.pm-avatar').click();
	const menu = page.getByRole('dialog', { name: 'Account' });
	await menu.getByRole('radio', { name }).click();
	await page.keyboard.press('Escape');
	await menu.waitFor({ state: 'hidden' });
}
