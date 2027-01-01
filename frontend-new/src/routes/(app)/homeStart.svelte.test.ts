import { page, userEvent } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import HomeMain from './HomeMain.svelte';
import { MemberStore, type MemberData } from './memberStore.svelte';

const preloadCode = vi.hoisted(() => vi.fn(async () => {}));
vi.mock('$app/navigation', async (original) => ({
	...(await original<typeof import('$app/navigation')>()),
	preloadCode,
}));

const pictures = vi.hoisted((): Record<string, string> => ({}));
vi.mock('$lib/home/pictures', () => ({ examplePicture: (key: string) => pictures[key] }));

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

	it('an example with a picture shows what came out first, and fills the box when chosen', async () => {
		pictures.till = 'data:image/gif;base64,R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw==';
		await render(HomeMain, { store: new MemberStore(data) });
		await page.getByRole('button', { name: 'Coffee shop checkout' }).click();
		await expect.element(page.getByRole('img', { name: 'Coffee shop checkout, made by Koda' })).toBeVisible();
		expect((box().element() as HTMLTextAreaElement).value).toBe('');
		await page.getByRole('button', { name: 'Start from this' }).click();
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
		expect((box().element() as HTMLTextAreaElement).value.startsWith('Build a checkout app')).toBe(true);
		delete pictures.till;
	});

	it('preloads the project page code as soon as someone starts typing', async () => {
		preloadCode.mockClear();
		await render(HomeMain, { store: new MemberStore(data) });
		expect(preloadCode).not.toHaveBeenCalled();
		await userEvent.type(box(), 'Kasir');
		expect(preloadCode).toHaveBeenCalledWith('/projects/preload');
	});
});
