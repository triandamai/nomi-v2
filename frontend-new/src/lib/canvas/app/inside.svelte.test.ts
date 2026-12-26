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

async function openApp(show: string | Component, { path = '', name = '', Socket }: { path?: string; name?: string; Socket?: unknown } = {}) {
	const frame = document.createElement('iframe');
	frame.name = name;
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
	if (Socket) (frame.contentWindow as unknown as { WebSocket: unknown }).WebSocket = Socket;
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

class PlainSocket extends EventTarget {
	constructor(
		public url: string,
		public protocol?: string,
	) {
		super();
	}
}

async function heardBy(name: string, protocol: string) {
	const app = await openApp('<h1>Kopi Teduh</h1>', { name, Socket: PlainSocket });
	const Socket = (app.frame.contentWindow as unknown as { WebSocket: typeof PlainSocket }).WebSocket;
	const socket = new Socket('ws://localhost', protocol);
	const heard: string[] = [];
	socket.addEventListener('message', (event) => heard.push((JSON.parse((event as MessageEvent).data) as { type: string }).type));
	socket.addEventListener('close', () => heard.push('close'));
	for (const type of ['connected', 'update', 'error', 'full-reload', 'prune', 'custom']) socket.dispatchEvent(new MessageEvent('message', { data: JSON.stringify({ type }) }));
	socket.dispatchEvent(new Event('close'));
	return heard;
}

describe('the version on screen while Koda writes', () => {
	const everything = ['connected', 'update', 'error', 'full-reload', 'prune', 'custom', 'close'];

	it('stays as it is when the page around it asks for that', async () => {
		expect(await heardBy('nomi-hold', 'vite-hmr')).toEqual(['connected', 'custom']);
	});

	it('leaves the app its own live connections', async () => {
		expect(await heardBy('nomi-hold', 'chat')).toEqual(everything);
	});

	it('changes at once anywhere else', async () => {
		expect(await heardBy('', 'vite-hmr')).toEqual(everything);
	});
});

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

	it('shows who else is on which part', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		const part = await app.pick('h1');
		await app.use('browse');
		expect(app.labels()).toEqual([]);
		const { at, tag, nth, selector } = part;
		app.send({ type: 'nomi:canvas-peers', peers: [{ id: 'u-sari', name: 'Sari', tone: '#0f766e', at, tag, nth, selector }] });
		await expect.poll(app.labels).toEqual(['Sari']);
		app.send({ type: 'nomi:canvas-peers', peers: [{ id: 'u-sari', name: 'Sari', tone: '#0f766e', at: null, tag, nth: 0, selector }] });
		await expect.poll(app.labels).toEqual(['Sari']);
		app.send({ type: 'nomi:canvas-peers', peers: [{ id: 'u-sari', name: 'Sari', tone: '#0f766e', at: null, tag, nth: 0, selector: 'h1:nope(' }] });
		await expect.poll(app.labels).toEqual([]);
	});

	it('tells React parts apart by the page that wrote them, not by the tools around it', async () => {
		const app = await openApp('<main><h2>Kopi susu</h2><h2>Americano</h2></main>');
		app.inner.querySelectorAll('h2').forEach((element, index) => {
			const stack = `Error: react-stack-top-frame\n    at exports.jsxDEV (http://localhost/.vite/deps/react_jsx-dev-runtime.js?v=1:333:28)\n    at App (http://localhost/src/App.tsx:${12 + index}:7)`;
			Object.assign(element, { __reactFiber$a1: { type: 'h2', _debugStack: { stack }, return: null } });
		});
		await app.use('edit');
		expect((await app.pick('h2')).repeats).toBe(1);
	});

	it('knows a Vue list shows one part many times', async () => {
		const app = await openApp('<main><p>Buka</p><p>Tutup</p><ul><li><b>Kopi susu</b></li><li><b>Americano</b></li></ul></main>');
		const owner = { type: { __file: 'src/App.vue' }, parent: null };
		for (const element of app.inner.querySelectorAll('main *')) Object.assign(element, { __vueParentComponent: owner, __vnode: { key: element.tagName === 'LI' ? element.textContent : null } });
		await app.use('edit');
		expect((await app.pick('li:last-child b')).repeats).toBe(2);
		expect((await app.pick('p')).repeats).toBe(1);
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

	it('shows a change only on the one it is for', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		const name = await app.pick('article h3');
		app.send({ type: 'nomi:canvas-render', items: [{ key: name.key, text: 'Latte aren', only: true }] });
		await expect.poll(() => [...app.inner.querySelectorAll('h3')].map((one) => one.textContent)).toEqual(['Latte aren', 'Americano']);
	});

	it('finds the part again after the app was loaded anew', async () => {
		const first = await openApp(Page);
		await first.use('edit');
		const { key, at, tag, nth } = await first.pick('article:nth-child(1) h3');
		const again = await openApp(Page);
		await again.use('edit');
		again.send({ type: 'nomi:canvas-render', items: [{ key, at, tag, nth, only: true, text: 'Latte aren' }] });
		await expect.poll(() => again.inner.querySelector('h3')!.textContent).toBe('Latte aren');
		expect((await again.pick('h1')).key).not.toBe(key);
	});

	it('puts space between things that are not in a row', async () => {
		const app = await openApp('<section><p style="margin:0">Satu</p><p style="margin:0">Dua</p></section>');
		await app.use('edit');
		const part = await app.pick('p');
		app.send({ type: 'nomi:canvas-pick', key: part.key, outer: true });
		await expect.poll(() => app.heard.filter((one) => one.type === 'nomi:element-selected').length).toBe(2);
		const outer = app.heard.filter((one) => one.type === 'nomi:element-selected')[1];
		app.send({ type: 'nomi:canvas-render', items: [{ key: outer.key, css: { '--nomi-between': '24px' } }] });
		await expect.poll(() => getComputedStyle(app.inner.querySelectorAll('p')[1]).marginTop).toBe('24px');
		expect(getComputedStyle(app.inner.querySelector('p')!).marginTop).toBe('0px');
	});

	it('after saving it stays on screen, and only what was not saved is still taken back', async () => {
		const app = await openApp('<main><h1>Kopi Teduh</h1><p>Buka</p></main>');
		await app.use('edit');
		const title = await app.pick('h1');
		const open = await app.pick('p');
		app.send({ type: 'nomi:canvas-render', items: [{ id: 'a', key: title.key, text: 'Kopi Senja' }, { id: 'b', key: open.key, text: 'Tutup' }] });
		await expect.poll(() => app.inner.querySelector('p')!.textContent).toBe('Tutup');
		app.send({ type: 'nomi:canvas-settle', ids: ['a'] });
		app.send({ type: 'nomi:canvas-render', items: [] });
		await expect.poll(() => app.inner.querySelector('p')!.textContent).toBe('Buka');
		expect(app.inner.querySelector('h1')!.textContent).toBe('Kopi Senja');
	});

	it('says which part it moved past, whatever is not on screen in between', async () => {
		const app = await openApp(Page);
		await app.use('edit');
		const title = await app.pick('h1');
		expect(title.order).toEqual({ index: 0, count: 4 });
		app.send({ type: 'nomi:canvas-render', items: [{ key: title.key, move: 1 }] });
		await expect.poll(() => app.inner.querySelector('main')!.firstElementChild!.tagName).toBe('BUTTON');
		app.send({ type: 'nomi:canvas-where', ask: 'x', keys: [title.key] });
		const { past } = (await app.next('nomi:where')) as unknown as { past: Record<string, { path: string; line: number }> };
		expect(past[title.key as string]).toMatchObject({ path: `${here}/Page.svelte`, line: 13 });
	});

	it('can be dragged to another place', async () => {
		const app = await openApp('<ul><li>Latte</li><li>Americano</li><li>Teh</li></ul>');
		await app.use('edit');
		await app.pick('li:nth-child(1)');
		const point = (name: string, selector: string, down = 0) => {
			const element = app.inner.querySelector(selector)!;
			const box = element.getBoundingClientRect();
			element.dispatchEvent(new PointerEvent(name, { bubbles: true, cancelable: true, pointerType: 'mouse', button: 0, clientX: box.left + 5, clientY: box.top + box.height / 2 + down }));
		};
		point('pointerdown', 'li:nth-child(1)');
		point('pointermove', 'li:nth-child(2)');
		point('pointermove', 'li:nth-child(3)', 4);
		point('pointerup', 'li:nth-child(3)', 4);
		expect(await app.next('nomi:dragged')).toMatchObject({ steps: 2 });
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

	it('still lists what is hidden, so it can come back', async () => {
		const app = await openApp('<h1>Kopi</h1><p style="display:none">Promo</p>');
		app.send({ type: 'nomi:canvas-layers' });
		const { layers } = (await app.next('nomi:layers')) as unknown as { layers: { name: string; hidden: boolean }[] };
		expect(layers.map(({ name, hidden }) => [name, hidden])).toEqual([['Kopi', false], ['Promo', true]]);
	});
});

describe('on a phone', () => {
	it('the sheet never covers the element, when the app gets less room', async () => {
		const app = await openApp('<div style="height:560px"></div><button>Bayar</button>');
		await app.use('edit');
		await app.pick('button');
		(app.inner.defaultView!.frameElement as HTMLElement).style.height = '260px';
		await expect.poll(() => app.inner.querySelector('button')!.getBoundingClientRect().bottom).toBeLessThanOrEqual(260);
	});
});
