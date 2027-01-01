import type { Attachment } from 'svelte/attachments';
import type { CodeLine } from '$lib/ds/chat/code';
import { languageOf } from './codeTokens';
import type { Ask, Painted } from './paint';
import { resolveLanguage } from './shiki';

// Code is coloured here, in the browser, not on the server: a Cloudflare Worker that spends too
// long on one request is stopped, and the page with it. A web worker does it, so the page never
// stutters; the words are on screen all along, and stay plain if anything goes wrong.

/** Code this short is still coloured on the page itself where a web worker can't start. */
const MAX_WITHOUT_WORKER = 20_000;
const NEAR = '400px';

type Waiting = { ask: Ask; done: (painted: Painted) => void };
const waiting = new Map<number, Waiting>();
let worker: Worker | null = null;
let broken = false;
let asked = 0;

const onPage = async ({ ask, done }: Waiting) => done(ask.code.length > MAX_WITHOUT_WORKER ? null : await import('./paint').then(({ paint }) => paint(ask)).catch(() => null));

function giveUp() {
	broken = true;
	worker?.terminate();
	worker = null;
	const left = [...waiting.values()];
	waiting.clear();
	for (const one of left) void onPage(one);
}

function start(): Worker | null {
	if (worker || broken) return worker;
	try {
		worker = new Worker(new URL('./colour.worker.ts', import.meta.url), { type: 'module' });
	} catch {
		broken = true;
		return null;
	}
	worker.onerror = giveUp;
	worker.onmessage = ({ data }: MessageEvent<{ id: number; painted: Painted }>) => {
		const one = waiting.get(data.id);
		waiting.delete(data.id);
		one?.done(data.painted);
	};
	return worker;
}

function askFor(ask: Ask): Promise<Painted> {
	return new Promise((done) => {
		const to = start();
		if (!to) return void onPage({ ask, done });
		const id = (asked += 1);
		waiting.set(id, { ask, done });
		to.postMessage({ id, ...ask });
	});
}

/** A file's lines in the code view's colours; null when it stays plain. */
export async function colourFile(code: string, path: string): Promise<CodeLine[] | null> {
	return languageOf(path) ? ((await askFor({ code, path })) as CodeLine[] | null) : null;
}

async function colourBlock(block: HTMLElement, lang: string) {
	const words = block.querySelector('code');
	const code = words?.textContent;
	if (!words || !code) return;
	const html = await askFor({ code, lang });
	if (typeof html !== 'string' || !words.isConnected || words.textContent !== code) return;
	const painted = new DOMParser().parseFromString(html, 'text/html').querySelector('code');
	if (painted?.textContent !== code) return;
	words.replaceChildren(...painted.childNodes);
	block.classList.replace('shiki-fallback', 'shiki');
}

/** Colours the plain code blocks in some rendered markdown as they come near the screen; `html` is what it shows now. */
export function colourCode(html: string): Attachment<HTMLElement> {
	return (root) => {
		if (!html.includes('shiki-fallback')) return;
		const seen = new IntersectionObserver(
			(entries) => {
				for (const { isIntersecting, target } of entries) {
					if (!isIntersecting) continue;
					seen.unobserve(target);
					void colourBlock(target as HTMLElement, (target as HTMLElement).dataset.lang ?? '');
				}
			},
			{ rootMargin: NEAR },
		);
		for (const block of root.querySelectorAll<HTMLElement>('pre.shiki-fallback[data-lang]')) if (resolveLanguage(block.dataset.lang)) seen.observe(block);
		return () => seen.disconnect();
	};
}
