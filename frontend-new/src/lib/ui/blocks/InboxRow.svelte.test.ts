import { createRawSnippet } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import InboxRow from './InboxRow.svelte';

function inRoot(width: number): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', 'dark');
	host.style.width = `${width}px`;
	document.body.append(host);
	return host;
}

const twoActions = createRawSnippet(() => ({
	render: () => '<div style="display: contents"><button type="button" class="nv-btn">Decline</button><button type="button" class="nv-btn">Join</button></div>',
}));
const box = (name: string) => page.getByRole('button', { name }).element().getBoundingClientRect();

describe('InboxRow', () => {
	beforeEach(() => page.viewport(900, 700));

	it('opens from anywhere on the row, by pointer and by keyboard', async () => {
		const host = inRoot(720);
		const onOpen = vi.fn();
		await render(InboxRow, { target: host, props: { title: 'Sari joined Mario’s space', detail: 'They can work on its projects.', time: '22 Nov', onOpen } });
		await page.getByText('They can work on its projects.').click({ force: true });
		expect(onOpen).toHaveBeenCalledTimes(1);
		(page.getByRole('button', { name: 'Sari joined Mario’s space' }).element() as HTMLButtonElement).focus();
		await page.getByRole('button', { name: 'Sari joined Mario’s space' }).click();
		expect(onOpen).toHaveBeenCalledTimes(2);
		host.remove();
	});

	it('marks an unread one read without opening it', async () => {
		const host = inRoot(720);
		const [onOpen, onMarkRead] = [vi.fn(), vi.fn()];
		await render(InboxRow, { target: host, props: { title: 'Your plan is now Pro', unread: true, onOpen, onMarkRead, markReadLabel: 'Mark read' } });
		await page.getByRole('button', { name: 'Mark read' }).click();
		expect(onMarkRead).toHaveBeenCalledTimes(1);
		expect(onOpen).not.toHaveBeenCalled();
		host.remove();
	});

	it('is plain text when there is nothing to open or answer', async () => {
		const host = inRoot(720);
		await render(InboxRow, { target: host, props: { title: 'Netflix', detail: 'Done', muted: true } });
		expect(host.querySelectorAll('button')).toHaveLength(0);
		await expect.element(page.getByRole('article', { name: 'Netflix' })).toBeVisible();
		host.remove();
	});

	it('keeps answers beside the copy on a wide screen, and gives them thumb size below it on a phone', async () => {
		const wide = inRoot(720);
		await render(InboxRow, { target: wide, props: { title: 'Budi invited you to Warung Kopi', detail: 'You’ll join as a member', actions: twoActions } });
		expect(box('Join').top).toBeLessThan(wide.querySelector('.ir-detail')!.getBoundingClientRect().bottom);
		wide.remove();

		const phone = inRoot(300);
		await render(InboxRow, { target: phone, props: { title: 'Budi invited you to Warung Kopi', detail: 'You’ll join as a member', actions: twoActions } });
		const [decline, join] = [box('Decline'), box('Join')];
		expect(decline.top).toBeGreaterThanOrEqual(phone.querySelector('.ir-detail')!.getBoundingClientRect().bottom);
		expect(Math.min(decline.height, join.height)).toBeGreaterThanOrEqual(44);
		expect(Math.abs(decline.width - join.width)).toBeLessThanOrEqual(1);
		expect(decline.right).toBeLessThanOrEqual(join.left);
		phone.remove();
	});

	it('wraps a long unbroken name instead of overflowing', async () => {
		const host = inRoot(300);
		await render(InboxRow, { target: host, props: { title: `${'Warungkopi'.repeat(12)} invited you`, detail: 'x'.repeat(200), time: '22 Nov', initials: 'WK' } });
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		host.remove();
	});
});
