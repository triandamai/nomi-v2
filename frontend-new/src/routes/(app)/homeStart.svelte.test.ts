import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import HomeMain from './HomeMain.svelte';
import { MemberStore, type MemberData } from './memberStore.svelte';

const data: MemberData = {
	person: { name: 'Budi Santoso', firstName: 'Budi' },
	usage: null,
	theme: 'light',
	unread: 0,
	workspaces: [{ id: 'org-1', name: 'Personal', tone: 'plain', meta: 'Owner', chosen: true }],
	projectsWorkspace: { id: 'org-1', name: 'Personal' },
	threads: [],
	projects: [],
	plans: true,
	models: { groups: [], current: null },
	showcase: { items: [], failed: false },
	crew: [],
	chat: { enterSends: true, startsWith: null },
	streamLoading: false,
};

const box = () => page.getByRole('textbox');

describe('Home, the first time', () => {
	it('shows what was typed on the website in the box, ready to be built', async () => {
		const store = new MemberStore(data);
		const start = vi.spyOn(store, 'startNewApp').mockResolvedValue(true);
		await render(HomeMain, { store, prompt: 'Kasir warung kopi & QRIS' });

		await expect.element(box()).toHaveValue('Kasir warung kopi & QRIS');
		await page.getByRole('button', { name: 'Build app' }).click();

		expect(start).toHaveBeenCalledWith('web', 'Kasir warung kopi & QRIS', 'build');
	});

	it('has four examples of apps, and each one fills the box', async () => {
		await render(HomeMain, { store: new MemberStore(data) });

		for (const [label, start] of [
			['Coffee shop checkout', 'Build a checkout app'],
			['Barbershop booking', 'Build a booking app'],
			['Freelancer invoices', 'Build an invoice app'],
			['Cake shop catalogue', 'Build an online catalogue'],
		]) {
			await page.getByRole('button', { name: label }).click();
			expect((box().element() as HTMLTextAreaElement).value.startsWith(start)).toBe(true);
		}
	});
});
