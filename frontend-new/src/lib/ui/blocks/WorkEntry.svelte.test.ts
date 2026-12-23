import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import WorkEntry from './WorkEntry.svelte';

const props = () => ({ name: 'Unpaid invoices', time: '08:00', label: 'Unpaid invoices, 08:00, Done', onOpen: vi.fn() });

describe('WorkEntry', () => {
	it('opens the job, and shows only when and what', async () => {
		const given = { ...props(), state: 'done' as const };
		const { container } = await render(WorkEntry, { props: given });
		expect(container.querySelector('.we')!.textContent!.replace(/\s+/g, ' ').trim()).toBe('08:00 Unpaid invoices');
		await page.getByRole('button', { name: 'Unpaid invoices, 08:00, Done' }).click();
		expect(given.onOpen).toHaveBeenCalledTimes(1);
	});

	it('says why it stands out when it needs someone', async () => {
		await render(WorkEntry, { props: { ...props(), state: 'waiting' as const, status: 'Waiting for your OK' } });
		await expect.element(page.getByText('Waiting for your OK')).toBeVisible();
	});
});
