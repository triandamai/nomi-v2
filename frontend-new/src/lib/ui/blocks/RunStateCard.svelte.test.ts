import '../tokens.css';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import RunStateCard from './RunStateCard.svelte';

describe('RunStateCard', () => {
	it.each([390, 320])('keeps a long action inside its button on a %ipx phone', async (width) => {
		await page.viewport(width, 844);
		const { container } = await render(RunStateCard, { kind: 'failed', title: 'Out of credits', primaryLabel: 'Switch to Nomi credits', secondaryLabel: 'Retry', onPrimary: () => {}, onSecondary: () => {} });
		for (const button of container.querySelectorAll('button')) {
			const words = document.createRange();
			words.selectNodeContents(button);
			const [text, box] = [words.getBoundingClientRect(), button.getBoundingClientRect()];
			expect(text.left - box.left, button.textContent!).toBeGreaterThanOrEqual(8);
			expect(box.right - text.right, button.textContent!).toBeGreaterThanOrEqual(8);
			expect(box.bottom).toBeGreaterThan(text.bottom);
		}
	});
});
