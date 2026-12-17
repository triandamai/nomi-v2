import { describe, expect, it } from 'vitest';
import { buildCssSnippet, buildSvelteSnippet, computeRedlines, hitTestInspectElement } from './inspect';
import type { FlowInspectElement } from './types';

const card: FlowInspectElement = {
	id: 'card',
	tag: 'div',
	component: 'Card',
	componentPath: 'src/lib/ui/primitives/Card.svelte',
	label: 'Sign in card',
	x: 100,
	y: 100,
	w: 400,
	h: 320,
	styles: { bgToken: '--nv-surface', radius: '12px', padding: '24px' },
};

const btn: FlowInspectElement = {
	id: 'btn',
	tag: 'button',
	component: 'Button',
	componentPath: 'src/lib/ui/primitives/Button.svelte',
	props: { variant: 'primary', size: 'lg' },
	label: 'Sign in',
	x: 124,
	y: 340,
	w: 352,
	h: 44,
	styles: {
		bgToken: '--nv-accent',
		colorToken: '--nv-accent-ink',
		font: 'Geist',
		size: '14px',
		weight: '600',
		radius: '8px',
		padding: '0px 16px',
	},
};

const sibling: FlowInspectElement = {
	id: 'input',
	tag: 'input',
	component: 'Input',
	componentPath: 'src/lib/ui/primitives/Input.svelte',
	props: { type: 'email' },
	label: 'Email',
	x: 124,
	y: 260,
	w: 352,
	h: 44,
	styles: { bgToken: '--nv-bg', borderToken: '--nv-border-strong' },
};

describe('screenshot dev inspect engine', () => {
	it('picks the smallest nested element under the cursor', () => {
		expect(hitTestInspectElement([card, btn, sibling], 200, 360)?.id).toBe('btn');
		expect(hitTestInspectElement([card, btn, sibling], 110, 120)?.id).toBe('card');
		expect(hitTestInspectElement([card, btn, sibling], 20, 20)).toBeNull();
	});

	it('computes inset redlines for nested elements and gap redlines for siblings', () => {
		const nested = computeRedlines(btn, card, 1280, 800);
		expect(nested.find((s) => s.id === 'in-left')?.label).toBe('24px');
		expect(nested.find((s) => s.id === 'in-right')?.label).toBe('24px');
		expect(nested.find((s) => s.id === 'in-bottom')?.label).toBe('36px');

		const sibs = computeRedlines(btn, sibling, 1280, 800);
		expect(sibs.find((s) => s.id === 'gap-top')?.label).toBe('36px');

		const frameEdges = computeRedlines(card, null, 1280, 800);
		expect(frameEdges.find((s) => s.id === 'edge-top')?.label).toBe('100px');
		expect(frameEdges.find((s) => s.id === 'edge-left')?.label).toBe('100px');
	});

	it('formats token-first CSS and Svelte snippets', () => {
		const css = buildCssSnippet(btn);
		expect(css).toContain('background: var(--nv-accent);');
		expect(css).toContain('color: var(--nv-accent-ink);');
		expect(css).toContain('border-radius: 8px;');

		expect(buildSvelteSnippet(btn)).toBe('<Button variant="primary" size="lg">Sign in</Button>');
		expect(buildSvelteSnippet(sibling)).toBe('<Input type="email" />');
	});
});
