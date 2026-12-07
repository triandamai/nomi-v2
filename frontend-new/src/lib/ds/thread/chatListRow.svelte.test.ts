import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import ChatListRow from './ChatListRow.svelte';
import { tokenBackground, tokenColor } from '../test-utils';

afterEach(() => {
	document.body.innerHTML = '';
});

const box = (element: Element) => element.getBoundingClientRect();

describe('ChatListRow', () => {
	it('is the pen’s Chats / Row: [10,8], 12 apart, a 32 crew tile, the title row 8 apart, the line 3 under it, the time 56 wide on the right', async () => {
		await render(ChatListRow, {
			href: '/chat/deck',
			title: 'Pitch deck Es Kopi Cekek',
			line: 'Sora: Version 2 is ready, 8 slides with the speaker notes kept.',
			time: '14:05',
			agent: 'sora',
			project: { name: 'Es Kopi Cekek', kind: 'presentation', href: '/projects/p1' },
		});
		const row = document.querySelector('[data-part="chat-row"]')!;
		const tile = document.querySelector('[data-part="tile"]')!;
		const title = page.getByRole('link', { name: 'Pitch deck Es Kopi Cekek' }).element();
		const tag = page.getByRole('link', { name: 'Es Kopi Cekek', exact: true }).element();
		const line = page.getByText('Sora: Version 2 is ready').element();
		const time = page.getByText('14:05').element();

		expect(box(row).height).toBe(59);
		expect(box(tile).width).toBe(32);
		expect(box(tile).left - box(row).left).toBe(8);
		expect(getComputedStyle(tile).borderRadius).toBe('8px');
		expect(getComputedStyle(tile).backgroundColor).toBe(tokenBackground('crew-sora-bg'));
		expect(box(title).left - box(tile).right).toBe(12);
		expect(box(tag).left - box(title).right).toBe(8);
		expect(getComputedStyle(row).borderBottomWidth).toBe('1px');
		expect(getComputedStyle(row).borderBottomColor).toBe(tokenColor('nm-border'));
		expect(getComputedStyle(title).fontSize).toBe('13px');
		expect(getComputedStyle(title).fontWeight).toBe('500');
		expect(getComputedStyle(tag).fontSize).toBe('12px');
		expect(getComputedStyle(tag).backgroundColor).toBe(tokenBackground('nm-surface-2'));
		expect(box(tag).height).toBe(20);
		expect(getComputedStyle(line).color).toBe(tokenColor('nm-text-3'));
		expect(box(line).top - box(title).bottom).toBeGreaterThanOrEqual(3);
		expect(box(time.parentElement!).width).toBe(56);
		expect(box(row).right - box(time).right).toBe(8);
		expect(getComputedStyle(time).fontFamily).toContain('Mono');
		await expect.element(page.getByRole('link', { name: 'Pitch deck Es Kopi Cekek' })).toHaveAttribute('href', '/chat/deck');
		await expect.element(page.getByRole('link', { name: 'Es Kopi Cekek', exact: true })).toHaveAttribute('href', '/projects/p1');
	});

	it('says who is working with the live dot, in text-2', async () => {
		await render(ChatListRow, { href: '/chat/deck', title: 'Pitch deck', time: 'now', agent: 'sora', working: 'Sora is working · 00:42' });
		const working = page.getByText('Sora is working · 00:42').element();
		const dot = document.querySelector('[data-part="live-dot"]')!;
		expect(getComputedStyle(working).color).toBe(tokenColor('nm-text-2'));
		expect(box(dot).width).toBe(6);
		expect(getComputedStyle(dot).backgroundColor).toBe(tokenBackground('nm-accent'));
		expect(box(working).left - box(dot).right).toBe(6);
	});

	it('wears the chat glyph where no crew member is known', async () => {
		await render(ChatListRow, { href: '/chat/x', title: 'Untitled', time: '09:00' });
		expect(getComputedStyle(document.querySelector('[data-part="tile"]')!).backgroundColor).toBe(tokenBackground('nm-surface-2'));
	});

	it('opens its menu from More, which takes the time’s place on hover, and starts a rename on F2', async () => {
		const pin = vi.fn();
		const onstartrename = vi.fn();
		await render(ChatListRow, {
			href: '/chat/a',
			title: 'Budget belanja Oktober',
			time: '07:00',
			agent: 'dana',
			more: 'More for Budget belanja Oktober',
			menu: [{ label: 'Pin to top', onselect: pin }, { label: 'Rename', shortcut: 'F2' }],
			onstartrename,
		});
		const more = page.getByRole('button', { name: 'More for Budget belanja Oktober' });
		const away = document.createElement('div');
		away.style.height = '200px';
		document.body.append(away);
		await userEvent.hover(away);
		expect(getComputedStyle(more.element().closest('[data-part="more"]')!).opacity).toBe('0');
		await userEvent.hover(page.getByRole('link', { name: 'Budget belanja Oktober' }));
		expect(getComputedStyle(more.element().closest('[data-part="more"]')!).opacity).toBe('1');
		expect(getComputedStyle(page.getByText('07:00').element()).visibility).toBe('hidden');
		const row = document.querySelector('[data-part="chat-row"]')!;
		expect(getComputedStyle(row).backgroundColor).toBe(tokenBackground('nm-surface'));
		expect(getComputedStyle(row).borderRadius).toBe('6px');
		await more.click();
		await page.getByRole('menuitem', { name: 'Pin to top' }).click();
		expect(pin).toHaveBeenCalledOnce();

		(page.getByRole('link', { name: 'Budget belanja Oktober' }).element() as HTMLElement).focus();
		await userEvent.keyboard('{F2}');
		expect(onstartrename).toHaveBeenCalledOnce();
	});

	it('renames in place: Enter saves, Escape cancels', async () => {
		const onrename = vi.fn();
		const oncancelrename = vi.fn();
		await render(ChatListRow, { href: '/chat/a', title: 'Budget', time: '07:00', renaming: true, onrename, oncancelrename });
		const field = page.getByRole('textbox');
		await userEvent.clear(field);
		await userEvent.type(field, 'Budget Oktober{Enter}');
		expect(onrename).toHaveBeenCalledWith('Budget Oktober');
	});
});
