import type { Page } from '@playwright/test';

export async function fromProfile(page: Page, role: 'button' | 'link', name: string) {
	await page.locator('.pm-avatar').click();
	const menu = page.getByRole('dialog', { name: 'Account' });
	await menu.getByRole(role, { name }).click();
	await menu.waitFor({ state: 'hidden' });
}
