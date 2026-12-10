import { render } from 'vitest-browser-svelte';
import { describe, expect, it } from 'vitest';
import { createRawSnippet } from 'svelte';
import Heading from '../typography/Heading.svelte';
import Text from '../typography/Text.svelte';
import Caption from '../typography/Caption.svelte';
import Code from '../typography/Code.svelte';
import Card from './Card.svelte';
import GradientSurface from './GradientSurface.svelte';
import Badge from './Badge.svelte';

const textSnippet = (value: string) =>
	createRawSnippet(() => ({
		render: () => `<span>${value}</span>`,
	}));

describe('DS v3 typography and primitives', () => {
	it('renders balanced headings, readable prose, captions, and monospace code', async () => {
		const heading = await render(Heading, { level: 1, size: 'display', children: textSnippet('Projects') });
		const h1 = heading.container.querySelector('h1')!;
		expect(getComputedStyle(h1).fontSize).toBe('28px');

		const body = await render(Text, { size: 'body', prose: true, tabular: true, children: textSnippet('Rp 249.000') });
		const p = body.container.querySelector('p')!;
		expect(getComputedStyle(p).fontSize).toBe('15px');
		expect(getComputedStyle(p).fontVariantNumeric).toContain('tabular-nums');

		const cap = await render(Caption, { size: 'micro', children: textSnippet('Updated 2m ago') });
		expect(getComputedStyle(cap.container.querySelector('p')!).fontSize).toBe('12px');

		const code = await render(Code, { children: textSnippet('src/app.css') });
		expect(getComputedStyle(code.container.querySelector('code')!).fontFamily).toContain('Geist Mono');
	});

	it('renders elevated Card with 3-layer alpha shadow and GradientSurface with Nomi Aura mesh and active ring', async () => {
		const card = await render(Card, { variant: 'elevated', children: textSnippet('Warung Kopi') });
		const cardEl = card.container.firstElementChild as HTMLElement;
		expect(getComputedStyle(cardEl).boxShadow).not.toBe('none');
		expect(getComputedStyle(cardEl).borderTopLeftRadius).toBe('16px');

		const aura = await render(GradientSurface, { variant: 'aura', children: textSnippet('Welcome') });
		const auraEl = aura.container.firstElementChild as HTMLElement;
		expect(getComputedStyle(auraEl).backgroundImage).toContain('radial-gradient');

		const ring = await render(GradientSurface, { variant: 'active-ring', active: true, children: textSnippet('Streaming') });
		expect(ring.container.querySelector('.aura-ring-spin')).not.toBeNull();
	});

	it('renders sentence-case Badge with dot indicator', async () => {
		const badge = await render(Badge, { label: 'Live', tone: 'accent', dot: true });
		expect(badge.container.textContent).toContain('Live');
		expect(badge.container.querySelector('[aria-hidden="true"]')).not.toBeNull();
	});
});
