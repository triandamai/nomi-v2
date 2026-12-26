import { readHtml } from './html';
import { readJsx } from './jsx';
import type { Language, Reader } from './part';
import { readSvelte } from './svelte';
import { readVue } from './vue';

const READERS: Record<Language, Reader> = { svelte: readSvelte, html: readHtml, jsx: readJsx, vue: readVue };

export function languageOf(path: string): Language | null {
	if (/\.svelte$/i.test(path)) return 'svelte';
	if (/\.html?$/i.test(path)) return 'html';
	if (/\.(jsx|tsx|js|ts)$/i.test(path)) return 'jsx';
	return /\.vue$/i.test(path) ? 'vue' : null;
}

export const readerFor = (language: Language): Reader => READERS[language];
export * from './part';
