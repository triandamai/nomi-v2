import type { CodeLine } from '$lib/ds/chat/code';
import { highlightLines, languageOf } from './codeTokens';
import { SHIKI_THEMES, SHIKI_TOKENIZE_TIME_LIMIT, loadShikiLanguage } from './shiki';

export type Ask = { code: string; lang: string } | { code: string; path: string };
export type Painted = string | CodeLine[] | null;

/** A block as Shiki's HTML in both themes, or a file as the code view's lines; null when it stays plain. */
export async function paint(ask: Ask): Promise<Painted> {
	if ('path' in ask) return languageOf(ask.path) ? highlightLines(ask.code, ask.path) : null;
	const ready = await loadShikiLanguage(ask.lang);
	return ready && ready.highlighter.codeToHtml(ask.code, { lang: ready.lang, themes: SHIKI_THEMES, defaultColor: false, tokenizeTimeLimit: SHIKI_TOKENIZE_TIME_LIMIT });
}
