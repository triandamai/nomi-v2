import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { m } from '$lib/paraglide/messages';
import ProjectOpening from './ProjectOpening.svelte';

const TEXT = 'Bikinkan aplikasi kasir untuk Kopi Teduh, ada menu, pesanan, dan laporan harian.';

describe('the project while it opens', () => {
	it('shows what was asked and what is really happening, in the place it will have', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProjectOpening, { text: TEXT, theme: 'light' });
		await expect.element(page.getByText(TEXT)).toBeVisible();
		await expect.element(page.getByRole('status')).toHaveTextContent(m.preview_place());
		expect(container.textContent).not.toContain('%');
	});

	it('is only the chat on a phone, nothing cut off', async () => {
		await page.viewport(320, 568);
		const { container } = await render(ProjectOpening, { text: 'a'.repeat(400), theme: 'dark' });
		expect(container.querySelector<HTMLElement>('.po-app')!.offsetParent).toBeNull();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(320);
	});
});
