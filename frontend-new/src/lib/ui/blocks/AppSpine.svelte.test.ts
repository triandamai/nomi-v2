import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import AppSpine from './AppSpine.svelte';

describe('AppSpine', () => {
	it('renders uniform 36x36 spine navigation buttons with active indicator and actions', async () => {
		const onToggleRail = vi.fn();
		const onToggleTheme = vi.fn();
		render(AppSpine, {
			active: 'projects',
			unread: 2,
			railOpen: true,
			theme: 'dark',
			personName: 'Mario Prasetyo',
			initials: 'MP',
			onToggleRail,
			onToggleTheme,
		});

		const appsLink = page.getByRole('link', { name: 'Apps' }).element() as HTMLElement;
		const homeLink = page.getByRole('link', { name: 'Home' }).element() as HTMLElement;
		expect(appsLink.getAttribute('data-active')).toBe('true');
		expect(appsLink.getAttribute('aria-current')).toBe('page');
		expect(Math.round(appsLink.getBoundingClientRect().width)).toBe(36);
		expect(Math.round(appsLink.getBoundingClientRect().height)).toBe(36);
		expect(Math.round(homeLink.getBoundingClientRect().width)).toBe(36);
		expect(Math.round(homeLink.getBoundingClientRect().height)).toBe(36);

		await page.getByRole('button', { name: 'Collapse sidebar' }).click();
		expect(onToggleRail).toHaveBeenCalledTimes(1);
		await page.getByRole('button', { name: 'Switch to light theme' }).click();
		expect(onToggleTheme).toHaveBeenCalledTimes(1);
	});
});
