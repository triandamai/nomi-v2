import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import Prose from '$lib/ui/primitives/Prose.svelte';
import { colourFile } from './colour';

const block = (code: string, lang = 'javascript') => `<pre data-lang="${lang}" class="shiki-fallback"><code>${code}</code></pre>`;
const hosts: HTMLElement[] = [];

function show(html: string, top = 0) {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.style.paddingTop = `${top}px`;
	document.body.append(host);
	hosts.push(host);
	return render(Prose, { target: host, props: { html } }).then((shown) => ({ host, shown, pre: () => host.querySelector('pre') as HTMLElement }));
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
	window.scrollTo(0, 0);
});

const coloured = (pre: HTMLElement) => vi.waitFor(() => expect(pre.querySelector('span[style*="--shiki-dark"]')).not.toBeNull(), 10_000);

describe('code coloured in the browser', () => {
	it('colours a block on screen without changing its words or its height', async () => {
		const { pre } = await show(block('const x = 1;\nconst tag = "&lt;b&gt;";'));
		await document.fonts.load('12px "Geist Mono Variable"');
		const [words, height] = [pre().textContent, pre().offsetHeight];
		await coloured(pre());
		expect(pre().textContent).toBe(words);
		expect(pre().offsetHeight).toBe(height);
		expect(pre().querySelector('b')).toBeNull();
	});

	it('waits until a block is scrolled near', async () => {
		const { pre } = await show(block('const far = 1;'), 6000);
		await new Promise((done) => setTimeout(done, 800));
		expect(pre().querySelector('span')).toBeNull();
		pre().scrollIntoView();
		await coloured(pre());
	});

	it('colours what replaces it', async () => {
		const { pre, shown } = await show(block('const one = 1;'));
		await coloured(pre());
		await shown.rerender({ html: block('const two = 2;') });
		expect(pre().textContent).toBe('const two = 2;');
		await coloured(pre());
	});

	it('leaves a language it does not know as it is', async () => {
		const { pre } = await show(block('hello', 'not-a-real-language'));
		await new Promise((done) => setTimeout(done, 300));
		expect(pre().innerHTML).toBe('<code>hello</code>');
	});

	it('colours a whole file for the code view', async () => {
		const lines = await colourFile('const price = 249000;\n', 'src/total.ts');
		expect(lines?.map((line) => line.map((token) => token.text).join(''))).toEqual(['const price = 249000;', '']);
		expect(lines?.[0].find((token) => token.text === 'const')?.kind).toBe('keyword');
		expect(await colourFile('words', 'notes.txt')).toBeNull();
	});
});
