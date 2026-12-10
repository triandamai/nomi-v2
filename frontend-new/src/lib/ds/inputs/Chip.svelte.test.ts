import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { GitBranch, Lightbulb } from '@lucide/svelte';
import Chip from './Chip.svelte';
import { tokenBackground, tokenColor } from '../test-utils';

describe('Chip', () => {
	it('picks a model in calm Geist Sans with a menu behind it', async () => {
		const onclick = vi.fn();
		await render(Chip, { kind: 'model', label: 'deepseek-flash', onclick });
		const chip = page.getByRole('button', { name: 'deepseek-flash' });
		await expect.element(chip).toHaveAttribute('aria-haspopup', 'menu');
		const style = getComputedStyle(chip.element());
		expect(style.height).toBe('32px');
		expect(style.backgroundColor).toBe(tokenBackground('nm-surface-subtle'));
		expect(getComputedStyle(page.getByText('deepseek-flash').element()).fontFamily).toContain('Geist');
		await chip.click();
		expect(onclick).toHaveBeenCalledOnce();
	});

	it('picks an option with its icon', async () => {
		const { container } = await render(Chip, { kind: 'option', label: 'Default', icon: Lightbulb });
		expect(container.querySelector('svg.lucide-lightbulb')?.getAttribute('width')).toBe('14');
		expect(getComputedStyle(page.getByText('Default').element()).fontSize).toBe('13px');
	});

	it('picks who to ask with their mascot', async () => {
		const { container } = await render(Chip, { kind: 'agent', label: 'Nomi', agent: 'nomi' });
		expect(container.querySelector('svg[viewBox="0 0 48 48"]')?.getAttribute('width')).toBe('20');
		expect(getComputedStyle(page.getByText('Nomi').element()).fontSize).toBe('14px');
	});

	it('names what a project was given without pretending to be a button', async () => {
		await render(Chip, { kind: 'provision', label: 'git repo', icon: GitBranch });
		expect(page.getByRole('button').elements()).toHaveLength(0);
		const label = page.getByText('git repo').element();
		expect(getComputedStyle(label).fontSize).toBe('12px');
		expect(getComputedStyle(label.parentElement!).height).toBe('28px');
		expect(getComputedStyle(label).color).toBe(tokenColor('nm-text-2'));
	});
});
