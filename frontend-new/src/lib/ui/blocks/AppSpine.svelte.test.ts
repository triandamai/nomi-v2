import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import AppSpine from './AppSpine.svelte';

describe('AppSpine', () => {
	it('renders uniform 36x36 spine navigation buttons with active indicator, and only the profile below', async () => {
		render(AppSpine, {
			active: 'projects',
			unread: 2,
			profile: createRawSnippet(() => ({ render: () => '<button type="button">MP</button>' })),
		});

		const appsLink = page.getByRole('link', { name: 'Apps' }).element() as HTMLElement;
		const homeLink = page.getByRole('link', { name: 'Home' }).element() as HTMLElement;
		expect(appsLink.getAttribute('data-active')).toBe('true');
		expect(appsLink.getAttribute('aria-current')).toBe('page');
		expect(Math.round(appsLink.getBoundingClientRect().width)).toBe(36);
		expect(Math.round(appsLink.getBoundingClientRect().height)).toBe(36);
		expect(Math.round(homeLink.getBoundingClientRect().width)).toBe(36);
		expect(Math.round(homeLink.getBoundingClientRect().height)).toBe(36);

		expect(page.getByRole('button').elements().map((button) => button.textContent)).toEqual(['MP']);
	});

	it('shows or hides the side panel when the page you are on is clicked again', async () => {
		const onCurrent = vi.fn();
		const { container } = await render(AppSpine, { active: 'schedule', current: '/schedule', onCurrent });
		const left = vi.fn((event: Event) => event.preventDefault());
		container.addEventListener('click', (event) => !event.defaultPrevented && left(event));
		await page.getByRole('link', { name: 'Schedule' }).click();
		expect(onCurrent).toHaveBeenCalledTimes(1);
		expect(left).not.toHaveBeenCalled();
		await page.getByRole('link', { name: 'Inbox' }).click();
		expect(onCurrent).toHaveBeenCalledTimes(1);
		expect(left).toHaveBeenCalledTimes(1);
	});

	it('puts Build right under chat, then Schedule, and marks the page you are on', async () => {
		render(AppSpine, { active: 'schedule' });
		const pages = page.getByRole('link').elements().map((link) => link.getAttribute('href'));
		expect(pages.slice(1, 6)).toEqual(['/', '/chats', '/projects', '/schedule', '/inbox']);
		await expect.element(page.getByRole('link', { name: 'Schedule' })).toHaveAttribute('aria-current', 'page');
	});
});
