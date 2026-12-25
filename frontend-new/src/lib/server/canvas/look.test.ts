import { describe, expect, it } from 'vitest';
import { lookAt } from './look';

const PAGE = `<main class="p-4">
	<h1 class="text-lg md:text-2xl">Menu</h1>
	<a href="/kontak" class="max-md:hidden">Kontak</a>
	{#each data.menu as item}
		<li class={item.kind}>{item.name}</li>
	{/each}
</main>
`;
const files: Record<string, string> = { 'src/routes/+page.svelte': PAGE, 'package.json': '{"devDependencies":{"tailwindcss":"^4"}}' };
const read = async (path: string) => files[path] ?? null;
const at = (line: number, column: number) => ({ path: 'src/routes/+page.svelte', line, column });
const none = { href: null, src: null };

describe('what can be changed', () => {
	it('a title: its text, its look and its order', async () => {
		expect(await lookAt({ at: at(2, 1), tag: 'h1', text: 'Menu', ...none }, read)).toEqual({
			text: 'fixed', one: false, style: true, bySize: true, differs: ['size'], hiddenOn: null, link: false, picture: false, up: 0, down: 2, order: true, fromData: false,
		});
	});

	it('a link that is hidden on phones', async () => {
		expect(await lookAt({ at: at(3, 1), tag: 'a', text: 'Kontak', href: '/kontak', src: null }, read)).toMatchObject({ link: true, hiddenOn: 'phone', differs: ['show'], up: 1, down: 1 });
	});

	it('a repeated part that comes from data', async () => {
		expect(await lookAt({ at: at(5, 2), tag: 'li', text: 'Kopi susu', ...none }, read)).toMatchObject({ text: 'data', style: false, order: false, fromData: true });
	});

	it('nothing, when the part is not there', async () => {
		expect(await lookAt({ at: { path: 'src/gone.svelte', line: 1, column: 0 }, tag: 'h1', text: 'Menu', ...none }, read)).toMatchObject({ text: 'none', style: false, order: false });
	});
});
