import type { Look } from '../edits';
import { Editing, type EditingApi } from '../editing.svelte';
import type { Theme } from '../theme';

const SIMPLE: Look = { text: 'fixed', one: false, style: true, bySize: true, differs: [], hiddenOn: null, link: false, picture: false, up: 1, down: 2, order: true, fromData: false };

export const DEMO_THEME: Theme = {
	path: 'src/routes/layout.css',
	wrap: { light: [':root'], dark: ['.dark'] },
	colours: [
		{ name: 'primary', light: '#0f766e', dark: '#2dd4bf' },
		{ name: 'primary-foreground', light: '#fafafa', dark: '#0b0d12' },
		{ name: 'background', light: '#fdfcf9', dark: '#090b0f' },
		{ name: 'foreground', light: '#1c1917', dark: '#f5f5f4' },
		{ name: 'card', light: '#ffffff', dark: '#141414' },
		{ name: 'border', light: '#e7e5e4', dark: '#292524' },
	],
	names: { primary: 'primary', background: 'background', foreground: 'foreground', card: 'card', border: 'border', 'on-primary': 'primary-foreground' },
	classes: ['primary', 'background', 'foreground', 'card', 'border'],
	channels: [],
	radius: { name: 'radius', value: '0.5rem' },
	fonts: { body: { name: 'font-sans', value: "'Plus Jakarta Sans', sans-serif" }, heading: { name: 'font-heading', value: 'Georgia, serif' } },
};

export const demoPart = (more: Record<string, unknown> = {}) => ({
	type: 'nomi:element-selected',
	key: 'demo-1',
	at: { path: 'src/routes/+page.svelte', line: 12, column: 2 },
	tag: 'button',
	nth: 0,
	repeats: 1,
	kind: 'button',
	name: 'Pesan sekarang',
	text: 'Pesan sekarang',
	classes: 'text-sm bg-primary',
	path: '/',
	order: { index: 1, count: 4 },
	looks: { color: 'rgb(250, 250, 250)', 'background-color': 'rgb(15, 118, 110)', 'font-size': '14px', 'font-weight': '500', 'text-align': 'center', 'border-radius': '8px', 'padding-left': '16px', 'border-top-width': '0px', display: 'inline-flex' },
	...more,
});

export const DEMO_LAYERS = {
	type: 'nomi:layers',
	layers: [
		{ key: 'demo-2', kind: 'header', name: '', depth: 0, count: 1, hidden: false },
		{ key: 'demo-3', kind: 'link', name: 'Kopi Senja', depth: 1, count: 1, hidden: false },
		{ key: 'demo-4', kind: 'heading', name: 'Kopi susu untuk sore yang panjang', depth: 0, count: 1, hidden: false },
		{ key: 'demo-1', kind: 'button', name: 'Pesan sekarang', depth: 0, count: 1, hidden: false },
		{ key: 'demo-5', kind: 'card', name: 'Es kopi gula aren', depth: 1, count: 6, hidden: false },
		{ key: 'demo-6', kind: 'text', name: 'Promo sampai 31 Des 2026', depth: 0, count: 1, hidden: true },
	],
	colours: [],
};

export function demoEditing({ look = {}, theme = DEMO_THEME, api = {}, send = () => {} }: { look?: Partial<Look>; theme?: Theme | null; api?: Partial<EditingApi>; send?: (message: Record<string, unknown>) => void } = {}): Editing {
	const editing: Editing = new Editing(
		(message) => {
			send(message);
			if (message.type === 'nomi:canvas-where') queueMicrotask(() => editing.hear({ type: 'nomi:where', ask: message.ask, spots: {}, past: {} }));
		},
		{
			look: async () => ({ ...SIMPLE, ...look }),
			theme: async () => theme,
			save: async (_page, edits) => ({ version: 13, before: 12, saved: edits.map((edit) => edit.id), refused: [] }),
			addPicture: async () => ({ src: '/images/es-kopi.png' }),
			pictures: async () => [],
			...api,
		},
	);
	editing.start();
	editing.hear(DEMO_LAYERS);
	return editing;
}
