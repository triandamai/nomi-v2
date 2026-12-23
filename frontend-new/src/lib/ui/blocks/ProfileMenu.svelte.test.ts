import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import ProfileMenu from './ProfileMenu.svelte';

const props = () => ({
	name: 'Budi Santoso',
	initials: 'BS',
	email: 'budi@nomi.test',
	theme: 'dark' as const,
	plan: { name: 'Free plan', used: 34 },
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
		expect(menu().getByRole('link').elements().map((link) => link.getAttribute('href'))).toEqual(['/settings', '/settings/workspaces', '/settings/plan', '/docs', '/settings/help']);
		expect(menu().getByRole('button').elements().map((row) => row.textContent!.trim())).toEqual(['Log out']);
	});

	it('runs what you pick and closes', async () => {
		const given = props();
		await render(ProfileMenu, { props: given });
		for (const [name, ran] of [['Log out', given.onSignOut]] as const) {
			await avatar().click();
			await menu().getByRole('button', { name }).click();
			expect(ran, name).toHaveBeenCalledTimes(1);
			expect(menu().query(), name).toBeNull();
		}
	});

	it('switches the theme in place, above Log out', async () => {
		const given = props();
		await render(ProfileMenu, { props: given });
		await avatar().click();
		const theme = menu().getByRole('radiogroup', { name: 'Theme' });
		await expect.element(theme.getByRole('radio', { name: 'Dark' })).toBeChecked();
		await theme.getByRole('radio', { name: 'Light' }).click();
		expect(given.onTheme).toHaveBeenLastCalledWith('light');
		await theme.getByRole('radio', { name: 'System' }).click();
		expect(given.onTheme).toHaveBeenLastCalledWith('system');
		await expect.element(theme).toBeVisible();
		const logOut = menu().getByRole('button', { name: 'Log out' });
		expect(theme.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(logOut.element().getBoundingClientRect().top);
	});

	it('says how much of the plan is used, and leaves the row out when that isn’t known', async () => {
		const { rerender } = await render(ProfileMenu, { props: props() });
		await avatar().click();
		await expect.element(menu().getByRole('link', { name: 'Free plan 34% used' })).toHaveAttribute('href', '/settings/plan');
		await rerender({ plan: null });
		expect(menu().getByRole('link', { name: /Free plan/ }).query()).toBeNull();
	});

	it('opens the community in its own tab once there is a link for it', async () => {
		await render(ProfileMenu, { props: { ...props(), community: 'https://discord.gg/nomi' } });
		await avatar().click();
		await expect.element(menu().getByRole('link', { name: 'Community' })).toHaveAttribute('href', 'https://discord.gg/nomi');
		await expect.element(menu().getByRole('link', { name: 'Community' })).toHaveAttribute('target', '_blank');
	});

	it('works by keyboard and gives focus back', async () => {
		await render(ProfileMenu, { props: props() });
		await avatar().click();
		await expect.element(menu().getByRole('link', { name: 'Settings', exact: true })).toHaveFocus();
		await userEvent.keyboard('{ArrowDown}');
		await expect.element(menu().getByRole('link', { name: 'Workspace settings' })).toHaveFocus();
		await userEvent.keyboard('{Escape}');
		expect(menu().query()).toBeNull();
		await expect.element(avatar()).toHaveFocus();
	});
});
