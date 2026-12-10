import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import { ArrowRight, Users } from '@lucide/svelte';
import Button from './Button.svelte';
import { tokenBackground, tokenColor } from '../test-utils';

const box = (element: Element) => getComputedStyle(element);

describe('Button', () => {
	it('is a 36px button with a 14px label and 8px radius, type=button unless it submits a form', async () => {
		await render(Button, { label: 'Start building' });
		const button = page.getByRole('button', { name: 'Start building' }).element();
		expect(button.getAttribute('type')).toBe('button');
		expect(box(button).height).toBe('36px');
		expect(box(button).borderTopLeftRadius).toBe('8px');
		expect(box(button).fontSize).toBe('14px');
	});

	it('paints each variant from semantic tokens', async () => {
		const cases = [
			{ variant: 'primary', background: 'nm-accent', color: 'nm-accent-ink', weight: '500' },
			{ variant: 'inverse', background: 'nm-text', color: 'nm-bg', weight: '500' },
			{ variant: 'secondary', background: 'nm-surface', color: 'nm-text', weight: '500' },
			{ variant: 'ghost', background: null, color: 'nm-text-2', weight: '500' },
			{ variant: 'danger', background: 'nm-danger-bg', color: 'nm-danger', weight: '500' },
		] as const;
		for (const c of cases) {
			const { container } = await render(Button, { label: c.variant, variant: c.variant });
			const style = box(container.querySelector('button')!);
			expect(style.backgroundColor, c.variant).toBe(c.background ? tokenBackground(c.background) : 'rgba(0, 0, 0, 0)');
			expect(style.color, c.variant).toBe(tokenColor(c.color));
			expect(style.fontWeight, c.variant).toBe(c.weight);
		}
	});

	it('puts a trailing icon after the label and a leading one before it with optical side padding', async () => {
		const { container } = await render(Button, { label: 'Start building', iconEnd: ArrowRight });
		const button = container.querySelector('button')!;
		const parts = [...button.children];
		expect(parts.map((part) => (part.querySelector('svg') ? 'icon' : part.textContent))).toEqual(['Start building', 'icon']);
		expect(button.querySelector('svg')?.getAttribute('width')).toBe('14');
		expect(box(button).paddingRight).toBe('12px');
		expect(box(button).paddingLeft).toBe('14px');

		const ghost = await render(Button, { label: 'Team and invites', variant: 'ghost', iconStart: Users });
		const ghostParts = [...ghost.container.querySelector('button')!.children];
		expect(ghostParts.map((part) => (part.querySelector('svg') ? 'icon' : part.textContent))).toEqual(['icon', 'Team and invites']);
	});

	it('does what it says when clicked or pressed', async () => {
		const onclick = vi.fn();
		await render(Button, { label: 'Open workspace', onclick });
		await page.getByRole('button', { name: 'Open workspace' }).click();
		await userEvent.keyboard('{Enter}');
		expect(onclick).toHaveBeenCalledTimes(2);
	});

	it('shows a high-contrast focus-visible ring when reached by keyboard', async () => {
		await render(Button, { label: 'Start building' });
		await userEvent.tab();
		const button = page.getByRole('button', { name: 'Start building' }).element();
		expect(document.activeElement).toBe(button);
		expect(box(button).outlineColor).toBe(tokenColor('nm-accent'));
		expect(box(button).outlineStyle).toBe('solid');
		expect(box(button).outlineWidth).toBe('2px');
		expect(box(button).outlineOffset).toBe('2px');
	});

	it('is dimmed and does nothing while disabled', async () => {
		const onclick = vi.fn();
		await render(Button, { label: 'Start building', disabled: true, onclick });
		const button = page.getByRole('button', { name: 'Start building' }).element() as HTMLButtonElement;
		expect(button.disabled).toBe(true);
		expect(box(button).opacity).toBe('0.45');
		button.click();
		expect(onclick).not.toHaveBeenCalled();
	});

	it('shows real progress while loading: a spinner and the label it is given, and no second click', async () => {
		const onclick = vi.fn();
		const { container } = await render(Button, { label: 'Deploying · 00:14', variant: 'inverse', loading: true, onclick });
		const button = page.getByRole('button', { name: 'Deploying · 00:14' }).element() as HTMLButtonElement;
		expect(button.getAttribute('aria-busy')).toBe('true');
		expect(button.disabled).toBe(true);
		expect(container.querySelector('svg.lucide-loader-circle')).not.toBeNull();
		expect(box(button).opacity).toBe('1');
	});

	it('is a link when it goes somewhere', async () => {
		await render(Button, { label: 'Open workspace', href: '/projects/warung' });
		const link = page.getByRole('link', { name: 'Open workspace' }).element();
		expect(link.getAttribute('href')).toBe('/projects/warung');
		expect(box(link).height).toBe('36px');
	});

	it('opens another site in a new tab, without handing it this page', async () => {
		await render(Button, { label: 'Add credits on DeepSeek', variant: 'secondary', href: 'https://platform.deepseek.com', external: true });
		const link = page.getByRole('link', { name: 'Add credits on DeepSeek' }).element();
		expect(link.getAttribute('target')).toBe('_blank');
		expect(link.getAttribute('rel')).toBe('noopener noreferrer');
	});

	it('can be shown hovered for the gallery without a pointer', async () => {
		await render(Button, { label: 'Add credits', variant: 'secondary', 'data-hover': true });
		expect(box(page.getByRole('button').element()).backgroundColor).toBe(tokenBackground('nm-surface-subtle'));
	});
});
