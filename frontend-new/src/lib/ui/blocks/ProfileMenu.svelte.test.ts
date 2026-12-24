import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import ProfileMenu from './ProfileMenu.svelte';

const props = () => ({
	name: 'Budi Santoso',
	initials: 'BS',
	email: 'budi@nomi.test',
	workspaces: [
		{ id: 'a', name: 'Budi Studio', chosen: true },
		{ id: 'b', name: 'Kedai Senja' },
	],
	dark: true,
	onWorkspace: vi.fn(),
	onTheme: vi.fn(),
	onSignOut: vi.fn(),
});

const avatar = () => page.getByRole('button', { name: 'Budi Santoso' });
const menu = () => page.getByRole('dialog', { name: 'Account' });

describe('ProfileMenu', () => {
	it('opens from the profile with who you are and where everything went', async () => {
		await render(ProfileMenu, { props: props() });
		expect(menu().query()).toBeNull();
		await avatar().click();
		await expect.element(menu().getByText('budi@nomi.test')).toBeVisible();
		await expect.element(menu().getByRole('button', { name: 'Budi Studio' })).toHaveAttribute('aria-pressed', 'true');
		expect(menu().getByRole('link').elements().map((link) => link.getAttribute('href'))).toEqual(['/settings']);
		expect(menu().getByRole('button').elements().map((row) => row.textContent!.trim())).toEqual(['Budi Studio', 'Kedai Senja', 'Light mode', 'Log out']);
	});

	it('runs what you pick and closes', async () => {
		const given = props();
		await render(ProfileMenu, { props: given });
		for (const [name, ran] of [['Kedai Senja', given.onWorkspace], ['Log out', given.onSignOut]] as const) {
			await avatar().click();
			await menu().getByRole('button', { name }).click();
			expect(ran, name).toHaveBeenCalledTimes(1);
			expect(menu().query(), name).toBeNull();
		}
	});

	it('switches to the other mode, and names where it goes', async () => {
		const given = props();
		const { rerender } = await render(ProfileMenu, { props: given });
		await avatar().click();
		await menu().getByRole('button', { name: 'Light mode' }).click();
		expect(given.onTheme).toHaveBeenCalledWith('light');
		await rerender({ dark: false });
		await avatar().click();
		await menu().getByRole('button', { name: 'Dark mode' }).click();
		expect(given.onTheme).toHaveBeenLastCalledWith('dark');
	});

	it('leaves the workspace list out when there is only one', async () => {
		await render(ProfileMenu, { props: { ...props(), workspaces: [{ id: 'a', name: 'Budi Studio', chosen: true }] } });
		await avatar().click();
		await expect.element(menu().getByText('budi@nomi.test')).toBeVisible();
		expect(menu().getByRole('button', { name: 'Budi Studio' }).query()).toBeNull();
	});

	it('works by keyboard and gives focus back', async () => {
		await render(ProfileMenu, { props: props() });
		await avatar().click();
		await expect.element(menu().getByRole('button', { name: 'Budi Studio' })).toHaveFocus();
		await userEvent.keyboard('{ArrowDown}');
		await expect.element(menu().getByRole('button', { name: 'Kedai Senja' })).toHaveFocus();
		await userEvent.keyboard('{Escape}');
		expect(menu().query()).toBeNull();
		await expect.element(avatar()).toHaveFocus();
	});
});
