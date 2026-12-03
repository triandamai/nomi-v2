import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from '@vitest/browser/context';
import ChatProjectCard from './ChatProjectCard.svelte';
import ProjectChip from './ProjectChip.svelte';

// Chat responses → Projects made in chat: Chat / Project Card (lEOBB, Opening l7eHug, Web app
// D2ssTQ, Video C8Mec) and Chat / Project Chip (Mna8Z).
describe('ChatProjectCard', () => {
	it('names the project and its kind, and opens it', async () => {
		const { container } = await render(ChatProjectCard, { name: 'Pitch deck for the bank', type: 'presentation', line: 'presentation · Sora is making it', href: '/projects/p1' });
		await expect.element(page.getByText('Pitch deck for the bank')).toBeVisible();
		await expect.element(page.getByText('presentation · Sora is making it')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Open project' })).toHaveAttribute('href', '/projects/p1');
		const tile = container.querySelector('[data-part="tile"]')!.getBoundingClientRect();
		expect([tile.width, tile.height]).toEqual([36, 36]);
	});

	it('counts down to opening by itself, and Stay here keeps the person in the chat', async () => {
		const onstay = vi.fn();
		await render(ChatProjectCard, { name: 'Booking page', type: 'web', line: 'web app · Rena is planning it', href: '/projects/p2', opening: { seconds: 3, onstay } });
		await expect.element(page.getByRole('status')).toHaveTextContent('opening in 3s');
		await page.getByRole('button', { name: 'Stay here' }).click();
		expect(onstay).toHaveBeenCalledOnce();
	});
});

describe('ProjectChip', () => {
	it('links to the project from the top bar', async () => {
		await render(ProjectChip, { name: 'Pitch deck for the bank', type: 'presentation', href: '/projects/p1' });
		const chip = page.getByRole('link', { name: 'Open Pitch deck for the bank' });
		await expect.element(chip).toHaveAttribute('href', '/projects/p1');
		expect(chip.element().getBoundingClientRect().height).toBe(24);
	});
});
