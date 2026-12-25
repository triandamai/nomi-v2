import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { helpDraft } from '$lib/settings/helpDraft.svelte';
import HelpPage from './+page.svelte';

const sent = vi.fn(async (..._: unknown[]) => ({ ok: true }));
vi.mock('$lib/settings/action', () => ({ settingsAction: (...all: unknown[]) => sent(...all) }));
vi.mock('$lib/settings/popup.svelte', () => ({ settingsPage: { url: new URL('http://localhost/settings/help') }, invalidate: vi.fn(async () => undefined) }));

const draw = () => render(HelpPage, { data: { threads: [], phone: false, theme: 'light' } as never });

describe('Settings, Help', () => {
	beforeEach(() => sent.mockClear());

	it('keeps the project attached to the message', async () => {
		helpDraft.fill({ text: 'Checkout does not open', project: { id: 'p1', name: 'Kasir Kopi' } });
		await draw();
		await expect.element(page.getByText('About Kasir Kopi')).toBeVisible();
		await page.getByRole('button', { name: 'Send' }).click();
		expect(sent).toHaveBeenCalledWith('/settings/help', 'ask', { kind: 'problem', body: 'Checkout does not open', project: 'p1' });
		await expect.element(page.getByText('About Kasir Kopi')).not.toBeInTheDocument();
	});

	it('leaves it out when the person takes it off, and never on the next visit', async () => {
		helpDraft.fill({ text: 'Hello', project: { id: 'p1', name: 'Kasir Kopi' } });
		const first = await draw();
		await page.getByRole('button', { name: 'Leave the project out' }).click();
		await page.getByRole('button', { name: 'Send' }).click();
		expect(sent).toHaveBeenCalledWith('/settings/help', 'ask', { kind: 'problem', body: 'Hello' });
		await first.unmount();
		await draw();
		await expect.element(page.getByText('About Kasir Kopi')).not.toBeInTheDocument();
	});
});
