import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import PresenceStrip, { type PresenceMember } from './PresenceStrip.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 640, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

const SIX_MEMBERS: PresenceMember[] = [
	{ id: 'u1', name: 'Mario', initials: 'MP', where: 'Preview', tone: 'plain', online: true, self: true },
	{ id: 'u2', name: 'Sari', initials: 'SW', where: 'Code · src/App.svelte', tone: 'teal', online: true },
	{ id: 'u3', name: 'Raka', initials: 'RP', where: 'Design', tone: 'orange', online: true },
	{ id: 'u4', name: 'Dina', initials: 'DR', where: 'Preview', tone: 'violet', online: true },
	{ id: 'u5', name: 'Budi', initials: 'BS', where: 'Database', tone: 'blue', online: true },
	{ id: 'u6', name: 'Ayu', initials: 'AL', where: 'Preview', tone: 'teal', online: false },
];

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('PresenceStrip', () => {
	it('collapses more than 4 avatars to +N and opens a Popover presence menu to follow a teammate', async () => {
		await page.viewport(1280, 800);
		const onFollow = vi.fn();
		const host = inRoot(640, 'dark');
		await render(PresenceStrip, {
			target: host,
			props: { members: SIX_MEMBERS, onFollow },
		});

		const trigger = page.getByRole('button', { name: /6 people here/i });
		await expect.element(trigger).toBeVisible();
		expect(host.querySelectorAll('[data-presence-avatar]')).toHaveLength(4);
		expect(host.textContent).toContain('+2');

		await userEvent.click(trigger);
		await expect.element(page.getByRole('dialog', { name: 'Who is here' })).toBeVisible();
		expect(host.textContent).toContain('Code · src/App.svelte');
		expect(host.textContent).toContain('You');

		const followBtns = page.getByRole('button', { name: 'Follow' });
		await userEvent.click(followBtns.first());
		expect(onFollow).toHaveBeenCalledWith('u2');
	});

	it('renders the Following banner and triggers onStopFollow', async () => {
		await page.viewport(1280, 800);
		const onStopFollow = vi.fn();
		const host = inRoot(640, 'light');
		await render(PresenceStrip, {
			target: host,
			props: { members: SIX_MEMBERS.slice(0, 3), followingId: 'u2', onStopFollow },
		});

		const status = page.getByRole('status');
		await expect.element(status).toBeVisible();
		expect(host.textContent).toContain('Following Sari');

		await userEvent.click(page.getByRole('button', { name: 'Stop following' }));
		expect(onStopFollow).toHaveBeenCalledTimes(1);
	});

	it('handles empty state cleanly without crashing or overflowing', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(480);
		await render(PresenceStrip, {
			target: host,
			props: { members: [], emptyLabel: 'Only you are here' },
		});
		expect(host.textContent).toContain('Only you are here');
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
	});

	it('keeps >=44px touch targets and zero horizontal overflow at 360px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'dark');
			await render(PresenceStrip, {
				target: host,
				props: {
					members: SIX_MEMBERS,
					followingId: 'u2',
					onFollow: vi.fn(),
					onStopFollow: vi.fn(),
				},
			});

			const trigger = host.querySelector('[data-presence-trigger]') as HTMLElement;
			expect(trigger.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

			const stopBtn = host.querySelector('[data-follow-stop]') as HTMLElement;
			expect(stopBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});

	it('supports display="avatars" and display="banner" modes independently and fits wide initials like MW cleanly', async () => {
		await page.viewport(1280, 800);
		const wideMembers: PresenceMember[] = [
			{ id: 'u1', name: 'Mega Wijaya', initials: 'MW', where: 'Code · checkout.svelte', tone: 'orange', online: true },
			{ id: 'u2', name: 'Budi Santoso', initials: 'BS', where: 'Preview', tone: 'teal', online: true },
		];

		const avatarsHost = inRoot(360, 'light');
		await render(PresenceStrip, {
			target: avatarsHost,
			props: { members: wideMembers, followingId: 'u1', display: 'avatars' },
		});
		expect(avatarsHost.querySelector('[data-presence-trigger]')).not.toBeNull();
		expect(avatarsHost.querySelector('[data-follow-stop]')).toBeNull();
		const mwAvatar = avatarsHost.querySelector('[data-presence-avatar]') as HTMLElement;
		expect(mwAvatar.scrollWidth).toBeLessThanOrEqual(mwAvatar.clientWidth);
		avatarsHost.remove();

		const bannerHost = inRoot(640, 'light');
		await render(PresenceStrip, {
			target: bannerHost,
			props: { members: wideMembers, followingId: 'u1', display: 'banner', onStopFollow: vi.fn() },
		});
		expect(bannerHost.querySelector('[data-presence-trigger]')).toBeNull();
		expect(bannerHost.querySelector('[data-follow-stop]')).not.toBeNull();
		bannerHost.remove();

		const narrowDeskHost = inRoot(360, 'dark');
		await render(PresenceStrip, {
			target: narrowDeskHost,
			props: { members: wideMembers },
		});
		const trigger = narrowDeskHost.querySelector('[data-presence-trigger]') as HTMLElement;
		expect(trigger.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
	});
});
