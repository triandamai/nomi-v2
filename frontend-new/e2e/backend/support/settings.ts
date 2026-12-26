import { expect, type Page } from '../../support/test';

export const popup = (page: Page) => page.getByRole('dialog', { name: 'Settings', exact: true });
export const menu = (page: Page) => page.getByRole('navigation', { name: 'Settings', exact: true });
export const row = (page: Page, title: string) => page.locator('.sr-row').filter({ has: page.getByText(title, { exact: true }) });

export async function openSettings(page: Page, section: string) {
	await page.goto(`/settings/${section}`, { waitUntil: 'networkidle' });
	await expect(page.getByRole('heading', { level: 1 }).last()).toBeVisible();
}
