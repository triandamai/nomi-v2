import { afterEach, describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import PeerCursor from './PeerCursor.svelte';

const hosts: HTMLElement[] = [];

function inStage(width = 400, height = 300, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.position = 'relative';
	host.style.width = `${width}px`;
	host.style.height = `${height}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('PeerCursor', () => {
	it('positions the pointer and name pill by percentage coordinates without exposing noisy screen-reader output', async () => {
		await page.viewport(1280, 800);
		const host = inStage(400, 200, 'dark');
		await render(PeerCursor, {
			target: host,
			props: { name: 'Sari', x: 50, y: 25, unit: 'percent', tone: 'teal' },
		});

		const stage = host.querySelector('[data-peer-cursor]') as HTMLElement;
		expect(stage).not.toBeNull();
		expect(stage.getAttribute('aria-hidden')).toBe('true');
		expect(stage.textContent).toContain('Sari');

		const pointer = host.querySelector('[data-peer-pointer]') as HTMLElement;
		const hostRect = host.getBoundingClientRect();
		const ptrRect = pointer.getBoundingClientRect();
		expect(Math.abs(ptrRect.left - (hostRect.left + 200))).toBeLessThanOrEqual(2);
		expect(Math.abs(ptrRect.top - (hostRect.top + 50))).toBeLessThanOrEqual(2);
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
	});

	it('positions accurately using pixel coordinates and supports peer tones in light mode', async () => {
		await page.viewport(1280, 800);
		const host = inStage(400, 240, 'light');
		await render(PeerCursor, {
			target: host,
			props: { name: 'Raka', x: 120, y: 80, unit: 'px', tone: 'orange' },
		});

		const pointer = host.querySelector('[data-peer-pointer]') as HTMLElement;
		const hostRect = host.getBoundingClientRect();
		const ptrRect = pointer.getBoundingClientRect();
		expect(Math.abs(ptrRect.left - (hostRect.left + 120))).toBeLessThanOrEqual(2);
		expect(Math.abs(ptrRect.top - (hostRect.top + 80))).toBeLessThanOrEqual(2);
		expect(host.querySelector('[data-tone="orange"]')).not.toBeNull();
	});

	it('stays inside stage bounds without horizontal overflow at 360px and 320px even near the right edge', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inStage(width, 200, 'dark');
			await render(PeerCursor, {
				target: host,
				props: { name: 'Bu Siti Kemang', x: 92, y: 60, unit: 'percent', tone: 'violet' },
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		}
	});

	it('hides cleanly when active is false', async () => {
		await page.viewport(1280, 800);
		const host = inStage(400, 200);
		await render(PeerCursor, {
			target: host,
			props: { name: 'Dina', x: 30, y: 40, active: false },
		});
		const layer = host.querySelector('[data-active="false"]') as HTMLElement;
		expect(layer).not.toBeNull();
	});

	it('meets WCAG AA >= 4.5:1 text contrast on all four peer cursor tones in both dark and light modes', async () => {
		await page.viewport(1280, 800);

		const toSrgb = (color: string): [number, number, number] => {
			const ctx = document.createElement('canvas').getContext('2d')!;
			ctx.fillStyle = color;
			ctx.fillRect(0, 0, 1, 1);
			const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
			return [r / 255, g / 255, b / 255];
		};

		const relLum = ([r, g, b]: [number, number, number]) => {
			const lin = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
			return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
		};

		const contrast = (fg: string, bg: string) => {
			const l1 = relLum(toSrgb(fg));
			const l2 = relLum(toSrgb(bg));
			return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
		};

		for (const theme of ['dark', 'light'] as const) {
			for (const tone of ['teal', 'orange', 'violet', 'blue'] as const) {
				const host = inStage(360, 160, theme);
				await render(PeerCursor, {
					target: host,
					props: { name: 'Mega Wijaya', x: 40, y: 40, tone },
				});
				const pill = host.querySelector('.pcur-pill') as HTMLElement;
				const styles = getComputedStyle(pill);
				expect(
					contrast(styles.color, styles.backgroundColor),
					`${theme} ${tone} contrast`,
				).toBeGreaterThanOrEqual(4.5);
				host.remove();
			}
		}
	});
});
