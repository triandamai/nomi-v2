import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { DesignTasteLesson } from '$lib/adapters/api';
import DesignTasteSection from './DesignTasteSection.svelte';

const hosts: HTMLElement[] = [];
function inWidth(width: number): HTMLElement {
	const host = document.createElement('div');
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}
beforeEach(() => page.viewport(960, 800));
afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

const picked: DesignTasteLesson = {
	id: 't1',
	summary: 'Preferred Warm Editorial (Fraunces + Inter) for fnb UI (ground #FAF7F2)',
	subject: 'fnb',
	kind: 'direction_win',
	created_at: '2026-12-20T00:00:00Z',
	direction: 'Warm Editorial',
	fonts: ['Fraunces', 'Inter'],
	ground: '#FAF7F2',
	comment: null,
};
const commented: DesignTasteLesson = { ...picked, id: 't2', kind: 'feedback_resolved', subject: 'education', direction: null, fonts: [], ground: null, comment: 'Harga lebih besar' };
const older: DesignTasteLesson = { ...picked, id: 't3', direction: null, fonts: [], ground: null, summary: 'Preferred quiet pages' };
const props = (lessons: DesignTasteLesson[] | null, more = {}) => ({ lessons, onforget: vi.fn(async () => true), onretry: vi.fn(), ...more });

describe('What Sora learned', () => {
	it('says each pick and comment in plain words, never the machine note', async () => {
		const target = inWidth(720);
		await render(DesignTasteSection, { target, props: props([picked, commented]) });
		await expect.element(page.getByText('You picked Warm Editorial')).toBeVisible();
		await expect.element(page.getByText('Food and drink, with Fraunces and Inter')).toBeVisible();
		await expect.element(page.getByText('You asked for “Harga lebih besar”')).toBeVisible();
		expect(target.textContent).not.toMatch(/fnb|ground|direction_win|·/);
	});

	it('still shows an older note that has only its summary', async () => {
		await render(DesignTasteSection, { target: inWidth(720), props: props([older]) });
		await expect.element(page.getByText('Preferred quiet pages')).toBeVisible();
	});

	it('forgets one only after they confirm', async () => {
		const given = props([picked, commented]);
		await render(DesignTasteSection, { target: inWidth(720), props: given });
		await userEvent.click(page.getByRole('button', { name: 'Forget Warm Editorial' }));
		expect(given.onforget).not.toHaveBeenCalled();
		await userEvent.click(page.getByRole('dialog').getByRole('button', { name: 'Forget it' }));
		expect(given.onforget).toHaveBeenCalledExactlyOnceWith('t1');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
	});

	it('keeps asking when it couldn’t forget', async () => {
		const given = props([picked], { onforget: vi.fn(async () => false) });
		await render(DesignTasteSection, { target: inWidth(720), props: given });
		await userEvent.click(page.getByRole('button', { name: 'Forget Warm Editorial' }));
		await userEvent.click(page.getByRole('dialog').getByRole('button', { name: 'Forget it' }));
		await expect.element(page.getByRole('dialog')).toBeVisible();
	});

	it('says so when there is nothing yet, and offers to try again when it couldn’t be read', async () => {
		const { unmount } = await render(DesignTasteSection, { target: inWidth(720), props: props([]) });
		await expect.element(page.getByText('Sora hasn’t learned your taste yet')).toBeVisible();
		await unmount();
		const given = props(null);
		await render(DesignTasteSection, { target: inWidth(720), props: given });
		await userEvent.click(page.getByRole('button', { name: 'Try again' }));
		expect(given.onretry).toHaveBeenCalledOnce();
	});

	it('fits a small phone, with buttons big enough to touch', async () => {
		await page.viewport(390, 844);
		const target = inWidth(320);
		await render(DesignTasteSection, { target, props: props([{ ...picked, direction: 'Koran Pagi Dengan Judul Yang Panjang Sekali' }, commented]) });
		expect(target.scrollWidth).toBeLessThanOrEqual(320);
		for (const button of target.querySelectorAll('button')) expect(button.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
	});
});
