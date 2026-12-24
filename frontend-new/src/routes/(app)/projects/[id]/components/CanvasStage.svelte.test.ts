import '$lib/ui/tokens.css';
import { createRawSnippet } from 'svelte';
import { beforeEach, describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import CanvasStage from './CanvasStage.svelte';

const box = (name: string) => document.querySelector(`[data-part="${name}"]`)!.getBoundingClientRect();
const filled = (name: string, style: string) => createRawSnippet(() => ({ render: () => `<div data-part="${name}" style="${style}"></div>` }));

async function show(width: number, height: number) {
	await page.viewport(width, height);
	const root = document.createElement('div');
	root.setAttribute('data-nv-root', '');
	root.style.cssText = `display: flex; width: ${width}px; height: ${height}px`;
	document.body.append(root);
	await render(CanvasStage, { target: root, props: { children: filled('app', 'flex: 1'), panel: filled('panel', 'width: 100%; height: 900px'), bar: filled('bar', 'width: 200px; height: 44px') } });
}

describe('CanvasStage', () => {
	beforeEach(() => document.body.replaceChildren());

	it('has the panel beside the app where there is room', async () => {
		await show(1000, 700);
		expect(box('app').width).toBe(712);
		expect(box('panel').left).toBeGreaterThanOrEqual(box('app').right);
	});

	it.each([[390, 700], [320, 420], [390, 330]])('the sheet never covers the app at %i by %i', async (width, height) => {
		await show(width, height);
		const panel = document.querySelector('.cst-panel')!.getBoundingClientRect();
		expect(box('app').bottom).toBeLessThanOrEqual(panel.top);
		expect(panel.width).toBe(width);
		expect(panel.bottom).toBe(height);
		expect(box('app').height).toBeGreaterThan(height / 2);
		expect(box('bar').bottom).toBeLessThanOrEqual(panel.top);
	});
});
