import { mount, unmount, type Component } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';
import inside from './inside.js?raw';
import Page from './fixtures/Page.svelte';

type Message = { type: string } & Record<string, unknown>;

const here = 'src/lib/canvas/app/fixtures';
const closing: (() => void)[] = [];

afterEach(() => {
	for (const close of closing.splice(0)) close();
});

async function openApp(show: string | Component, { path = '' }: { path?: string } = {}) {
	const frame = document.createElement('iframe');
	frame.style.cssText = 'position:fixed;inset:0;width:900px;height:600px;border:0;background:white;z-index:50';
	const heard: Message[] = [];
	const listen = (event: MessageEvent) => {
		if (event.source === frame.contentWindow) heard.push(event.data as Message);
	};
	window.addEventListener('message', listen);
	const ready = new Promise((resolve) => frame.addEventListener('load', resolve, { once: true }));
	frame.srcdoc = `<!doctype html><html><head><style>body{margin:0;font:16px system-ui}main,button,a,ul,li{display:block}</style></head><body>${typeof show === 'string' ? show : ''}</body></html>`;
	document.body.append(frame);
	await ready;
	const inner = frame.contentDocument!;
	const app = typeof show === 'string' ? null : mount(show, { target: inner.body });
	const script = inner.createElement('script');
	script.textContent = path ? inside.replace('const page = () =>', `const page = () => ${JSON.stringify(path)} ||`) : inside;
	inner.head.append(script);
	closing.push(() => {
		if (app) void unmount(app);
		window.removeEventListener('message', listen);
		frame.remove();
	});
	const next = (type: string, from = 0) => expect.poll(() => heard.slice(from).find((message) => message.type === type)).toBeTruthy().then(() => heard.slice(from).find((message) => message.type === type)!);
	const send = (message: Message) => frame.contentWindow!.postMessage(message, '*');
	const click = (selector: string, name = 'click') => {
		const element = inner.querySelector(selector)!;
		const box = element.getBoundingClientRect();
		element.dispatchEvent(new MouseEvent(name, { bubbles: true, cancelable: true, clientX: box.left + 4, clientY: box.top + 4 }));
	};
	const pick = async (selector: string) => {
		const from = heard.length;
		click(selector);
		return next('nomi:element-selected', from);
	};
	const use = async (mode: string) => {
		send({ type: 'nomi:toolbar-mode', mode, words: { button: 'Tombol', heading: 'Judul', link: 'Tautan' } });
		await expect.poll(() => inner.documentElement.style.cursor).toBe(mode === 'browse' ? '' : mode === 'comment' ? 'crosshair' : 'default');
	};
	const labels = () => [...(inner.querySelector('nomi-canvas')?.shadowRoot?.querySelectorAll('b') ?? [])].map((label) => label.textContent);
	await next('nomi:canvas-ready');
	return { frame, inner, heard, next, send, click, pick, use, labels };
}

describe('clicking in the running app', () => {
	it('points to the exact line of what was clicked', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		const title = await app.pick('h1');
		expect(title).toMatchObject({ at: { path: `${here}/Page.svelte`, line: 12, column: 1 }, tag: 'h1', kind: 'heading', text: 'Kopi Teduh', repeats: 1, classes: 'font-medium' });
		await expect.poll(app.labels).toEqual(['Judul Kopi Teduh']);
	});

	it('points a ready-made button to the page that uses it', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		expect(await app.pick('button')).toMatchObject({ at: { path: `${here}/Page.svelte`, line: 13, column: 1 }, kind: 'button', name: 'Bayar' });
	});

	it('says how many places one change touches', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		expect(await app.pick('article:first-child small')).toMatchObject({
			at: { path: `${here}/MenuCard.svelte`, usedAt: [{ path: `${here}/Page.svelte`, line: 18, column: 4 }] },
			repeats: 2,
			text: 'Stok hari ini',
		});
	});

	it('picks the button around an icon first, and the icon on the next click', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		expect(await app.pick('a svg path')).toMatchObject({ tag: 'a', name: 'Lihat menu' });
		expect(await app.pick('a svg path')).toMatchObject({ tag: 'svg' });
	});

	it('leaves the app alone until a tool is chosen', async () => {
		const app = await openApp('<button onclick="document.title = \'terpakai\'">Pakai</button>');
		app.click('button');
		expect(app.inner.title).toBe('terpakai');
		app.inner.title = '';
		await app.use('edit');
		await app.pick('button');
		expect(app.inner.title).toBe('');
	});

	it('finds an element of a plain page by its place in the page', async () => {
		const app = await openApp('<header>Kopi</header><section><h2>Menu</h2><p>Latte</p></section>', { path: '/menu.html' });
		await app.use('edit');
		expect(await app.pick('p')).toMatchObject({ at: { page: '/menu.html', nodes: [1, 1] }, text: 'Latte' });
	});

	it('listens to nobody but the page around it', async () => {
		const app = await openApp(Page);
		app.frame.contentWindow!.dispatchEvent(new MessageEvent('message', { data: { type: 'nomi:toolbar-mode', mode: 'edit' }, source: app.frame.contentWindow }));
		app.click('h1');
		await new Promise((resolve) => setTimeout(resolve, 60));
		expect(app.heard.some((message) => message.type === 'nomi:element-selected')).toBe(false);
	});

	it('keeps several elements in select mode and one in edit mode', async () => {
		const app = await openApp(Page);
		await app.use('select');
		await app.pick('h1');
		await app.pick('button');
		await expect.poll(app.labels).toEqual(['Judul Kopi Teduh', 'Tombol Bayar']);
		await app.use('edit');
		await app.pick('h1');
		await app.pick('button');
		await expect.poll(app.labels).toEqual(['Tombol Bayar']);
	});
});

describe('showing a change before it is saved', () => {
	it('shows it everywhere it will change, and takes it all back', async () => {
		const app = await openApp(Page);
		const before = app.inner.body.innerHTML;
		await app.use('edit');
		const small = await app.pick('article small');
		const title = await app.pick('h1');
		app.send({ type: 'nomi:canvas-render', items: [{ key: small.key, text: 'Stok $& terbatas' }, { key: title.key, css: { color: 'rgb(255, 0, 0)' } }] });
		await expect.poll(() => [...app.inner.querySelectorAll('small')].map((one) => one.textContent)).toEqual(['Stok $& terbatas', 'Stok $& terbatas']);
		expect(getComputedStyle(app.inner.querySelector('h1')!).color).toBe('rgb(255, 0, 0)');
		app.send({ type: 'nomi:canvas-render', items: [] });
		await expect.poll(() => app.inner.querySelector('small')!.textContent).toBe('Stok hari ini');
		expect(app.inner.body.innerHTML.replace(/ style=""/g, '')).toBe(before);
	});

	it('hides, moves and copies, and puts everything back', async () => {
		const app = await openApp('<ul><li>Latte</li><li>Americano</li><li>Teh</li></ul>');
		await app.use('edit');
		const latte = await app.pick('li:nth-child(1)');
		const tea = await app.pick('li:nth-child(3)');
		const list = () => [...app.inner.querySelectorAll('li')].filter((item) => item.style.display !== 'none').map((item) => item.textContent);
		app.send({ type: 'nomi:canvas-render', items: [{ key: latte.key, move: 1 }] });
		await expect.poll(list).toEqual(['Americano', 'Latte', 'Teh']);
		app.send({ type: 'nomi:canvas-render', items: [{ key: tea.key, move: -2 }, { key: latte.key, copy: true }] });
		await expect.poll(list).toEqual(['Teh', 'Latte', 'Latte', 'Americano']);
		app.send({ type: 'nomi:canvas-render', items: [{ key: latte.key, hidden: true }] });
		await expect.poll(list).toEqual(['Americano', 'Teh']);
		app.send({ type: 'nomi:canvas-render', items: [] });
		await expect.poll(list).toEqual(['Latte', 'Americano', 'Teh']);
	});

	it('keeps showing the change when Koda refreshes the page meanwhile', async () => {
		const app = await openApp('<main><h1>Kopi Teduh</h1></main>');
		await app.use('edit');
		const title = await app.pick('h1');
		app.send({ type: 'nomi:canvas-render', items: [{ key: title.key, text: 'Kopi Senja' }] });
		await expect.poll(() => app.inner.querySelector('h1')!.textContent).toBe('Kopi Senja');
		app.inner.querySelector('main')!.innerHTML = '<h1>Kopi Teduh</h1>';
		await expect.poll(() => app.inner.querySelector('h1')!.textContent).toBe('Kopi Senja');
	});

	it('lets a person type in the place itself, and keeps typed code as text', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		const title = await app.pick('h1');
		app.send({ type: 'nomi:canvas-type', key: title.key });
		const element = app.inner.querySelector('h1')!;
		await expect.poll(() => element.getAttribute('contenteditable')).toBe('plaintext-only');
		element.textContent = '<b>Kopi</b>  {senja}';
		element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
		expect(await app.next('nomi:text-typed')).toMatchObject({ key: title.key, from: 'Kopi Teduh', to: '<b>Kopi</b> {senja}' });
		expect(element.textContent).toBe('Kopi Teduh');
		expect(element.hasAttribute('contenteditable')).toBe(false);
	});

	it('shows theme colours at once', async () => {
		const app = await openApp('<p style="color:var(--primary)">Harga</p>');
		app.send({ type: 'nomi:canvas-theme', css: ':root{--primary:rgb(0, 128, 0)}' });
		await expect.poll(() => getComputedStyle(app.inner.querySelector('p')!).color).toBe('rgb(0, 128, 0)');
	});
});

describe('the list of layers', () => {
	it('names things in order, and shows a repeated card once', async () => {
		const app = await openApp(Page);
		app.send({ type: 'nomi:canvas-layers' });
		const { layers } = (await app.next('nomi:layers')) as unknown as { layers: { kind: string; name: string; depth: number; count: number }[] };
		expect(layers.map(({ kind, name, depth, count }) => [depth, kind, name, count])).toEqual([
			[0, 'part', '', 1],
			[1, 'heading', 'Kopi Teduh', 1],
			[1, 'button', 'Bayar', 1],
			[1, 'link', 'Lihat menu', 1],
			[2, 'icon', '', 1],
			[1, 'list', '', 1],
			[2, 'item', 'Latte Rp 28.000 Stok hari ini', 2],
			[3, 'card', 'Latte Rp 28.000 Stok hari ini', 1],
			[4, 'heading', 'Latte', 1],
			[4, 'text', 'Rp 28.000', 1],
			[4, 'text', 'Stok hari ini', 1],
		]);
	});
});

describe('on a phone', () => {
	it('moves the page so the element stays above the sheet', async () => {
		const app = await openApp('<div style="height:560px"></div><button>Bayar</button>');
		await app.use('edit');
		const button = await app.pick('button');
		app.send({ type: 'nomi:canvas-sight', key: button.key, bottom: 300 });
		await expect.poll(() => app.inner.querySelector('button')!.getBoundingClientRect().bottom).toBeLessThanOrEqual(300);
		app.send({ type: 'nomi:canvas-sight', bottom: 0 });
		await expect.poll(() => app.inner.body.style.paddingBottom).toBe('');
	});
});
