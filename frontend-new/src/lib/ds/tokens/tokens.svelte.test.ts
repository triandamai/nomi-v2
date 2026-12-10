import { afterEach, describe, expect, it } from 'vitest';
import doc from './tokens.json';

type Token = { light?: string; dark?: string; value?: string | number };
const tokens = doc.tokens as Record<string, Token>;

function resolveColor(value: string): string {
	const el = document.createElement('span');
	el.style.color = value;
	document.body.append(el);
	const computed = getComputedStyle(el).color;
	el.remove();
	return computed;
}

function probe(theme: 'dark' | 'light', classes: string): HTMLElement {
	const wrapper = document.createElement('div');
	wrapper.dataset.theme = theme;
	wrapper.innerHTML = `<p class="${classes}">probe</p>`;
	document.body.append(wrapper);
	return wrapper.firstElementChild as HTMLElement;
}

afterEach(() => {
	document.body.innerHTML = '';
});

describe('Tailwind theme', () => {
	for (const theme of ['dark', 'light'] as const) {
		it(`maps colour utilities to the ${theme} OKLCH tokens`, () => {
			const element = probe(theme, 'bg-surface text-text border border-border-strong outline-accent');
			const style = getComputedStyle(element);
			expect(style.backgroundColor).toBe(resolveColor(tokens['nm-surface'][theme]!));
			expect(style.color).toBe(resolveColor(tokens['nm-text'][theme]!));
			expect(style.borderTopColor).toBe(resolveColor(tokens['nm-border-strong'][theme]!));
			expect(style.outlineColor).toBe(resolveColor(tokens['nm-accent'][theme]!));
		});

		it(`gives each agent its colour in ${theme}`, () => {
			const element = probe(theme, 'bg-crew-koda-bg text-crew-koda-ink');
			const style = getComputedStyle(element);
			expect(style.backgroundColor).toBe(resolveColor(tokens['crew-koda-bg'][theme]!));
			expect(style.color).toBe(resolveColor(tokens['crew-koda-ink'][theme]!));
		});
	}

	it('uses DS v3 typography, concentric radii, layered shadows, and Nomi Aura gradients', () => {
		const element = probe('dark', 'font-sans text-ui rounded-sm shadow-card');
		const style = getComputedStyle(element);
		expect(style.fontFamily).toContain('Geist');
		expect(style.fontSize).toBe('14px');
		expect(style.borderTopLeftRadius).toBe('8px');
		expect(style.boxShadow).not.toBe('none');

		const mono = getComputedStyle(probe('dark', 'font-mono text-label rounded-md'));
		expect(mono.fontFamily).toContain('Geist Mono');
		expect(mono.fontSize).toBe('12px');
		expect(mono.borderTopLeftRadius).toBe('12px');

		const aura = getComputedStyle(probe('light', 'bg-aura'));
		expect(aura.backgroundImage).toContain('radial-gradient');
	});

	it('has no colours, radii or shadows besides the design system tokens', () => {
		const style = getComputedStyle(probe('dark', 'bg-red-500 text-blue-600 rounded-4xl shadow-lg'));
		expect(style.backgroundColor).toBe('rgba(0, 0, 0, 0)');
		expect(style.color).toBe(resolveColor(tokens['nm-text'].dark!));
		expect(style.borderTopLeftRadius).toBe('0px');
		expect(style.boxShadow).toBe('none');
	});

	it('provides concentric radii across sm, md, lg, and xl', () => {
		const radius = (name: string) => getComputedStyle(probe('dark', name)).borderTopLeftRadius;
		expect([radius('rounded-sm'), radius('rounded-md'), radius('rounded-lg'), radius('rounded-xl')]).toEqual(['8px', '12px', '16px', '20px']);
	});

	it('sets the page ground and text from the tokens', () => {
		const page = getComputedStyle(document.body);
		expect(page.fontFamily).toContain('Geist');
		expect(page.fontSize).toBe('14px');
	});
});
