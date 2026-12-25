import { describe, expect, it } from 'vitest';
import type { Change, Edit } from '$lib/canvas/edits';
import type { Place } from '$lib/canvas/bridge';
import { changeFiles } from './apply';

const PACKAGE = JSON.stringify({ devDependencies: { tailwindcss: '^4.3.0' } });
const MENU = 'src/routes/menu/+page.svelte';
const CARD = 'src/lib/components/MenuCard.svelte';

const PAGE = `<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.ts';
	import MenuCard from '#lib/components/MenuCard.svelte';
	let { data } = $props();
	const hours = [{ day: 'Senin', time: '08.00' }, { day: 'Minggu', time: 'Tutup' }];
</script>

<main class="p-4">
	<h1 class="text-lg font-bold">Menu &amp; harga</h1>
	<p>{data.lead}</p>
	<Button size="lg">Bayar</Button>
	<img src="/kopi.jpg" alt="Kopi" />
	<a href="/kontak">Kontak</a>

	{#each hours as hour}
		<li class="text-sm">{hour.day}</li>
	{/each}
	<MenuCard title="Kopi susu" price={18000} />
</main>
`;
const CARD_CODE = `<script lang="ts">
	let { title, price }: { title: string; price: number } = $props();
</script>

<article class="rounded-lg border p-4">
	<h3 class={['font-medium', price > 0 && 'mt-1']}>{title}</h3>
</article>
`;
const FILES: Record<string, string> = { 'package.json': PACKAGE, [MENU]: PAGE, [CARD]: CARD_CODE };

function spot(path: string, code: string, needle: string) {
	const at = code.indexOf(needle);
	const before = code.slice(0, at).split('\n');
	return { path, line: before.length, column: before[before.length - 1].length };
}
const at = (needle: string): Place => spot(MENU, PAGE, needle);
const edit = (place: Place, tag: string, change: Change, id = 'one'): Edit => ({ id, at: place, tag, change });
const text = (from: string, to: string): Change => ({ kind: 'text', from, to });
const run = (edits: Edit[], files = FILES) => changeFiles(edits, async (path) => files[path] ?? null, ['primary']);

function changedLines(before: string, after: string): string[] {
	const old = before.split('\n');
	return after.split('\n').filter((line, index) => line !== old[index]);
}

describe('text', () => {
	it('one text changes one line', async () => {
		const { files, saved, refused } = await run([edit(at('<Button'), 'button', text('Bayar', 'Bayar sekarang'))]);
		expect(refused).toEqual([]);
		expect(saved).toEqual(['one']);
		expect(changedLines(PAGE, files.get(MENU)!.content)).toEqual(['\t<Button size="lg">Bayar sekarang</Button>']);
	});

	it('typed code stays text', async () => {
		const { files } = await run([edit(at('<h1'), 'h1', text('Menu & harga', '<script>{alert(1)}</script>'))]);
		expect(changedLines(PAGE, files.get(MENU)!.content)).toEqual(['\t<h1 class="text-lg font-bold">&lt;script&gt;&#123;alert(1)&#125;&lt;/script&gt;</h1>']);
	});

	it('text from data is refused and says so', async () => {
		const { files, refused } = await run([edit(at('<p>'), 'p', text('Kopi pagi', 'Kopi sore'))]);
		expect(refused).toEqual([{ id: 'one', why: 'from_data' }]);
		expect(files.size).toBe(0);
	});

	it('a list written in the page itself is changed where it stands', async () => {
		const { files } = await run([edit(at('<li'), 'li', text('Minggu', 'Ahad'))]);
		expect(changedLines(PAGE, files.get(MENU)!.content)).toEqual(["\tconst hours = [{ day: 'Senin', time: '08.00' }, { day: 'Ahad', time: 'Tutup' }];"]);
	});

	it('text a part gets from the page is changed on that page', async () => {
		const place = { ...spot(CARD, CARD_CODE, '<h3'), usedAt: [spot(MENU, PAGE, '<MenuCard')] };
		const { files } = await run([edit(place, 'h3', text('Kopi susu', "Kopi susu 'aren'"))]);
		expect([...files.keys()]).toEqual([MENU]);
		expect(changedLines(PAGE, files.get(MENU)!.content)).toEqual(['\t<MenuCard title="Kopi susu &#39;aren&#39;" price={18000} />']);
	});

	it('text that is no longer there is not touched', async () => {
		const { files, refused } = await run([edit(at('<Button'), 'button', text('Pesan', 'Beli'))]);
		expect(refused).toEqual([{ id: 'one', why: 'changed' }]);
		expect(files.size).toBe(0);
	});

	it('finds the text again when the lines above it moved', async () => {
		const moved = PAGE.replace('<main class="p-4">', '<main class="p-4">\n\t<p>Baru</p>');
		const { files } = await run([edit(at('<Button'), 'button', text('Bayar', 'Beli')), edit(at('<h1'), 'h1', text('Menu & harga', 'Menu'), 'two')], { ...FILES, [MENU]: moved });
		expect(changedLines(moved, files.get(MENU)!.content)).toEqual(['\t<h1 class="text-lg font-bold">Menu</h1>', '\t<Button size="lg">Beli</Button>']);
	});
});

describe('safety', () => {
	it.each(['../other/+page.svelte', '/etc/passwd.html', 'node_modules/a/index.js', '.svelte-kit/x.svelte', 'src/..\\x.svelte'])('a path outside the project is refused: %s', async (path) => {
		const asked: string[] = [];
		const answer = await changeFiles([edit({ path, line: 1, column: 0 }, 'h1', text('a', 'b'))], async (one) => (asked.push(one), '<h1>a</h1>'), []);
		expect(answer.refused).toEqual([{ id: 'one', why: 'not_supported' }]);
		expect(asked).not.toContain(path);
	});

	it('only colours the app has are accepted', async () => {
		const { refused } = await run([edit(at('<h1'), 'h1', { kind: 'style', set: { color: 'x-rainbow' }, screens: 'all', shape: { control: false, row: false } })]);
		expect(refused).toEqual([{ id: 'one', why: 'not_supported' }]);
	});

	it('everything else in the file is the same, letter for letter', async () => {
		const windows = PAGE.replaceAll('\n', '\r\n');
		const { files } = await run([edit(at('<h1'), 'h1', text('Menu & harga', 'Menu'))], { ...FILES, [MENU]: windows });
		expect(files.get(MENU)!.content).toBe(windows.replace('Menu &amp; harga', 'Menu'));
	});

	it('one edit that fails does not lose the others', async () => {
		const { files, saved, refused } = await run([edit(at('<p>'), 'p', text('Kopi pagi', 'x'), 'a'), edit(at('<a '), 'a', text('Kontak', 'Hubungi'), 'b')]);
		expect(saved).toEqual(['b']);
		expect(refused).toEqual([{ id: 'a', why: 'from_data' }]);
		expect(files.get(MENU)!.content).toContain('>Hubungi</a>');
	});
});

describe('looks', () => {
	const style = (set: object, screens: 'all' | 'phone' = 'all'): Change => ({ kind: 'style', set, screens, shape: { control: false, row: false } });

	it('changes one class and leaves the others', async () => {
		const { files } = await run([edit(at('<h1'), 'h1', style({ size: '3xl', color: 'primary' }))]);
		expect(changedLines(PAGE, files.get(MENU)!.content)).toEqual(['\t<h1 class="text-3xl font-bold text-primary">Menu &amp; harga</h1>']);
	});

	it('two changes for two sizes both land', async () => {
		const { files, saved } = await run([edit(at('<h1'), 'h1', style({ size: '3xl' }), 'a'), edit(at('<h1'), 'h1', style({ size: 'xl' }, 'phone'), 'b')]);
		expect(saved).toEqual(['a', 'b']);
		expect(files.get(MENU)!.content).toContain('<h1 class="text-3xl font-bold max-md:text-xl">');
	});

	it('adds a class where there was none', async () => {
		const { files } = await run([edit(at('<Button'), 'button', style({ radius: 'full' }))]);
		expect(files.get(MENU)!.content).toContain('<Button class="rounded-full" size="lg">Bayar</Button>');
	});

	it('changes the fixed part of a class that is worked out', async () => {
		const { files } = await run([edit(spot(CARD, CARD_CODE, '<h3'), 'h3', style({ weight: 'bold' }))]);
		expect(files.get(CARD)!.content).toContain("class={['font-bold', price > 0 && 'mt-1']}");
	});

	it('an app without Tailwind gets a plain style', async () => {
		const page = '<!doctype html>\n<html>\n<body>\n\t<h1 style="margin: 0; color: red">Halo</h1>\n</body>\n</html>\n';
		const { files } = await run([edit({ page: '/', nodes: [0] }, 'h1', style({ color: '#0f766e', size: '3xl' }))], { 'index.html': page });
		expect(files.get('index.html')!.content).toContain('<h1 style="margin: 0; color: #0f766e; font-size: 30px; line-height: 36px">Halo</h1>');
	});
});

describe('pictures and links', () => {
	it('swaps the picture and its description', async () => {
		const { files } = await run([edit(at('<img'), 'img', { kind: 'image', from: '/kopi.jpg', to: '/es-kopi.jpg', alt: 'Es kopi "susu"' })]);
		expect(files.get(MENU)!.content).toContain('<img src="/es-kopi.jpg" alt="Es kopi &quot;susu&quot;" />');
	});

	it('changes where a link goes', async () => {
		const { files } = await run([edit(at('<a '), 'a', { kind: 'link', from: '/kontak', to: 'https://wa.me/62812' })]);
		expect(files.get(MENU)!.content).toContain('<a href="https://wa.me/62812">Kontak</a>');
	});
});

describe('order', () => {
	it('moves a part, with its own line', async () => {
		const { files } = await run([edit(at('<h1'), 'h1', { kind: 'move', steps: 1 })]);
		expect(files.get(MENU)!.content).toContain('<main class="p-4">\n\t<p>{data.lead}</p>\n\t<h1 class="text-lg font-bold">Menu &amp; harga</h1>\n\t<Button');
		const back = await run([edit(at('<a '), 'a', { kind: 'move', steps: -2 })]);
		expect(back.files.get(MENU)!.content).toContain('</p>\n\t<a href="/kontak">Kontak</a>\n\t<Button');
	});

	it('moves past the part a person sees next to it, not past one that is not on screen', async () => {
		const page = '<main>\n\t<h1>Menu</h1>\n\t{#if data.promo}\n\t\t<p>Promo</p>\n\t{/if}\n\t<MenuCard />\n\t<p>Akhir</p>\n</main>\n';
		const past = { ...spot(CARD, CARD_CODE, '<article'), usedAt: [spot(MENU, page, '<MenuCard')] };
		const { files } = await run([edit(spot(MENU, page, '<h1'), 'h1', { kind: 'move', steps: 1, past })], { ...FILES, [MENU]: page });
		expect(files.get(MENU)!.content).toContain('{/if}\n\t<MenuCard />\n\t<h1>Menu</h1>\n\t<p>Akhir</p>');
	});

	it('copies a part together with a change to it, and removes one', async () => {
		const { files, saved } = await run([
			edit(at('<a '), 'a', text('Kontak', 'Hubungi'), 'a'),
			edit(at('<a '), 'a', { kind: 'copy' }, 'b'),
			edit(at('<img'), 'img', { kind: 'remove' }, 'c'),
		]);
		expect(saved).toEqual(['a', 'b', 'c']);
		expect(files.get(MENU)!.content).toContain('<Button size="lg">Bayar</Button>\n\t<a href="/kontak">Hubungi</a>\n\t<a href="/kontak">Hubungi</a>\n');
	});

	it('leaves a repeated part alone', async () => {
		const { refused } = await run([edit(at('<li'), 'li', { kind: 'copy' })]);
		expect(refused).toEqual([{ id: 'one', why: 'not_supported' }]);
	});
});

describe('other kinds of apps', () => {
	const TSX = `import { Button } from '@/components/ui/button';

export default function Page({ items }: { items: string[] }) {
	return (
		<main className="p-4">
			<h1 className="text-lg">Menu</h1>
			<Button>Bayar</Button>
			{items.map((item) => (
				<li key={item}>{item}</li>
			))}
		</main>
	);
}
`;
	const VUE = `<script setup lang="ts">
const { title } = defineProps<{ title: string }>();
</script>

<template>
	<main class="p-4">
		<h1 class="text-lg">Menu</h1>
		<h2>{{ title }}</h2>
	</main>
</template>

<style scoped>
h1 { color: red; }
</style>
`;

	it('React', async () => {
		const files = { 'package.json': PACKAGE, 'src/App.tsx': TSX };
		const place = spot('src/App.tsx', TSX, '<h1');
		const answer = await run([edit(place, 'h1', text('Menu', 'Menu {baru}'), 'a'), edit(place, 'h1', { kind: 'style', set: { size: '2xl' }, screens: 'all', shape: { control: false, row: false } }, 'b'), edit(spot('src/App.tsx', TSX, '<li'), 'li', text('Kopi', 'Teh'), 'c')], files);
		expect(changedLines(TSX, answer.files.get('src/App.tsx')!.content)).toEqual(['\t\t\t<h1 className="text-2xl">Menu &#123;baru&#125;</h1>']);
		expect(answer.refused).toEqual([{ id: 'c', why: 'from_data' }]);
	});

	it('Vue', async () => {
		const files = { 'package.json': PACKAGE, 'src/App.vue': VUE };
		const answer = await run([edit({ path: 'src/App.vue', find: { tag: 'h1', classes: 'text-lg', text: 'Menu' } }, 'h1', text('Menu', 'Menu baru'), 'a'), edit({ path: 'src/App.vue', find: { tag: 'h2', classes: '', text: 'Halo' } }, 'h2', text('Halo', 'Hai'), 'b')], files);
		expect(changedLines(VUE, answer.files.get('src/App.vue')!.content)).toEqual(['\t\t<h1 class="text-lg">Menu baru</h1>']);
		expect(answer.refused).toEqual([{ id: 'b', why: 'from_data' }]);
	});

	it('Vue: a list in the page, and words that are worked out', async () => {
		const code = VUE.replace('<h2>{{ title }}</h2>', '<Button>Bayar</Button>\n\t\t<p>Sudah bayar: {{ count }}</p>\n\t\t<li v-for="item in menu" :key="item"><b>{{ item }}</b></li>').replace('</script>', "const menu = ['Kopi susu', 'Americano'];\n</script>");
		const files = { 'package.json': PACKAGE, 'src/App.vue': code };
		const find = (tag: string, said: string) => ({ path: 'src/App.vue', find: { tag, classes: '', text: said } });
		const answer = await run([edit(find('b', 'Americano'), 'b', text('Americano', 'Kopi hitam'), 'a'), edit(find('p', 'Sudah bayar: 0'), 'p', text('Sudah bayar: 0', 'Lunas'), 'b')], files);
		expect(changedLines(code, answer.files.get('src/App.vue')!.content)).toEqual(["const menu = ['Kopi susu', 'Kopi hitam'];"]);
		expect(answer.refused).toEqual([{ id: 'b', why: 'from_data' }]);
	});

	it('Vue: never takes another part for the one inside a ready-made piece', async () => {
		const code = VUE.replace('<h2>{{ title }}</h2>', '<Card />\n\t\t<p>Buka tiap hari</p>');
		const answer = await run([edit({ path: 'src/App.vue', find: { tag: 'p', classes: 'text-sm', text: 'Mulai Rp 18.000' } }, 'p', { kind: 'style', set: { size: '2xl' }, screens: 'all', shape: { control: false, row: false } }, 'a')], { 'package.json': PACKAGE, 'src/App.vue': code });
		expect(answer.files.size).toBe(0);
		expect(answer.refused).toHaveLength(1);
	});

	it('plain HTML, by its place on the page', async () => {
		const page = '<!doctype html>\n<html><head><title>Kopi</title></head>\n<body>\n<nav><a href="/">Beranda</a></nav>\n<main><h1>Kopi Teduh</h1><p>Buka < 24 jam</p></main>\n</body></html>';
		const answer = await run([edit({ page: '/menu', nodes: [1, 0] }, 'h1', text('Kopi Teduh', 'Kopi & Teh'))], { 'menu.html': page });
		expect(answer.files.get('menu.html')!.content).toBe(page.replace('Kopi Teduh', 'Kopi &amp; Teh'));
	});

	it('anything else is left to Koda', async () => {
		const { refused } = await run([edit({ path: 'src/pages/index.astro', line: 1, column: 0 }, 'h1', text('a', 'b'))], { 'src/pages/index.astro': '<h1>a</h1>' });
		expect(refused).toEqual([{ id: 'one', why: 'not_supported' }]);
	});
});

it('tells Koda what changed, in one line for each change', async () => {
	const { files } = await run([edit(at('<Button'), 'button', text('Bayar', 'Beli'), 'a'), edit(at('<h1'), 'h1', { kind: 'style', set: { size: '3xl' }, screens: 'phone', shape: { control: false, row: false } }, 'b')]);
	expect(files.get(MENU)!.what).toEqual(['the text "Bayar" is now "Beli"', 'the look of <h1>: size 3xl, on phones only']);
});
