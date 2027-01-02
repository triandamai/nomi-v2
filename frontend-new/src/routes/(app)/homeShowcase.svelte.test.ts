import { page, userEvent } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import type { ShowcaseApp } from '$lib/adapters/api';
import HomeMain from './HomeMain.svelte';
import { MemberStore, type MemberData } from './memberStore.svelte';

vi.mock('$app/navigation', async (original) => ({
	...(await original<typeof import('$app/navigation')>()),
	preloadCode: vi.fn(async () => {}),
}));

const PICTURE = 'data:image/gif;base64,R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw==';

const app = (over: Partial<ShowcaseApp>): ShowcaseApp => ({
	id: 's1',
	name: 'Kopi Senja',
	blurb: 'Menu and till',
	url: 'https://senja.nomiapp.example',
	stack: 'SvelteKit',
	team: 'Kopi Kita',
	category: 'Food & Beverage',
	thumbnail: PICTURE,
	remixable: true,
	showcased_at: '2026-12-12T00:00:00Z',
	...over,
});

const data = (items: ShowcaseApp[] = [], over: Partial<MemberData> = {}): MemberData => ({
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
	showcase: { items, failed: false },
	crew: [],
	chat: { enterSends: true, startsWith: null },
	streamLoading: false,
	...over,
});

const gallery = () => page.getByRole('region', { name: 'Showcase' });
const cards = () => gallery().getByRole('img', { name: /preview$/ });

describe('The showcase on Home', () => {
	it('shows Nomi templates even when nobody has shared an app, and the rest on Browse all', async () => {
		await render(HomeMain, { store: new MemberStore(data()) });

		await expect.element(gallery()).toBeVisible();
		await expect.element(gallery().getByRole('tab', { name: 'Nomi templates' })).toHaveAttribute('aria-selected', 'true');
		expect(cards().all()).toHaveLength(4);
		await gallery().getByRole('button', { name: 'Browse all' }).click();
		expect(cards().all()).toHaveLength(6);
		await gallery().getByRole('button', { name: 'Show less' }).click();
		expect(cards().all()).toHaveLength(4);
	});

	it('a template opens its picture and message, then fills the box and puts the cursor there', async () => {
		await render(HomeMain, { store: new MemberStore(data()) });

		await gallery().getByRole('button', { name: 'Preview the Coffee bar template' }).click();
		const dialog = page.getByRole('dialog');
		await expect.element(dialog.getByRole('img', { name: 'Preview of the Coffee bar template' })).toBeVisible();
		await expect.element(dialog.getByText('Build a checkout app for a coffee shop', { exact: false })).toBeVisible();
		expect(dialog.element().textContent).not.toContain('Koda made this');
		await dialog.getByRole('button', { name: 'Start from this' }).click();

		const box = page.getByRole('textbox', { name: 'Prompt' });
		await expect.element(dialog).not.toBeInTheDocument();
		await expect.element(box).toHaveFocus();
		expect((box.element() as HTMLTextAreaElement).value.startsWith('Build a checkout app')).toBe(true);
	});

	it('search looks through every template, and says so when nothing matches', async () => {
		await render(HomeMain, { store: new MemberStore(data()) });
		const search = gallery().getByRole('searchbox');

		await userEvent.fill(search, 'invitation');
		expect(cards().all()).toHaveLength(1);
		await expect.element(gallery().getByRole('button', { name: 'Browse all' })).not.toBeInTheDocument();

		await userEvent.fill(search, 'zzz');
		await expect.element(gallery().getByText('Nothing matches “zzz”')).toBeVisible();
		await gallery().getByRole('button', { name: 'Clear search' }).click();
		expect(cards().all()).toHaveLength(4);
	});

	it('community apps show their own picture; one that may be copied is remixed, another is opened', async () => {
		const store = new MemberStore(data([app({}), app({ id: 's2', name: 'Studio Foto', url: 'https://foto.nomiapp.example', remixable: false, thumbnail: null })]));
		const remix = vi.spyOn(store, 'remixShowcase').mockResolvedValue(true);
		await render(HomeMain, { store });

		await gallery().getByRole('tab', { name: 'Community' }).click();
		await expect.element(gallery().getByRole('img', { name: 'Kopi Senja preview' })).toHaveAttribute('src', PICTURE);
		await gallery().getByRole('button', { name: 'Remix Kopi Senja' }).click();
		expect(remix).toHaveBeenCalledWith('s1');

		const visit = gallery().getByRole('link', { name: 'Open Studio Foto in a new tab' });
		await expect.element(visit).toHaveAttribute('href', 'https://foto.nomiapp.example');
		await expect.element(visit).toHaveAttribute('target', '_blank');
		await expect.element(gallery().getByRole('button', { name: 'Remix Studio Foto' })).not.toBeInTheDocument();
	});

	it('the community tab says how to be on it when it is empty, and offers another try when it failed', async () => {
		const store = new MemberStore(data());
		await render(HomeMain, { store });
		await gallery().getByRole('tab', { name: 'Community' }).click();
		await expect.element(gallery().getByText('No community builds yet')).toBeVisible();

		const retry = vi.spyOn(store, 'retryHomeData').mockResolvedValue(undefined);
		store.showcaseFailed = true;
		await expect.element(gallery().getByText('Couldn’t load community builds')).toBeVisible();
		await gallery().getByRole('button', { name: 'Try again' }).click();
		expect(retry).toHaveBeenCalled();
	});

	it('the arrow keys move between the two tabs', async () => {
		await render(HomeMain, { store: new MemberStore(data()) });
		await gallery().getByRole('tab', { name: 'Nomi templates' }).click();
		await userEvent.keyboard('{ArrowRight}');
		await expect.element(gallery().getByRole('tab', { name: 'Community' })).toHaveFocus();
		await expect.element(gallery().getByRole('tab', { name: 'Community' })).toHaveAttribute('aria-selected', 'true');
	});
});
