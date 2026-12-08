import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Every string the person reads comes from messages/{en,id}.json. A key that exists in one
// language only shows the raw key in the other, and a placeholder missing from a translation
// silently drops a value (a name, an amount) from the sentence.

function load(locale: string): Record<string, string> {
	const raw = JSON.parse(readFileSync(new URL(`../../messages/${locale}.json`, import.meta.url), 'utf8')) as Record<string, unknown>;
	return Object.fromEntries(Object.entries(raw).filter(([key]) => key !== '$schema')) as Record<string, string>;
}

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();

describe('messages', () => {
	const en = load('en');
	const id = load('id');

	it('names each key once: a second one silently replaces the first’s copy everywhere it’s used', () => {
		for (const locale of ['en', 'id']) {
			const text = readFileSync(new URL(`../../messages/${locale}.json`, import.meta.url), 'utf8');
			const keys = [...text.matchAll(/^\t"([^"]+)":/gm)].map((match) => match[1]);
			expect(keys.filter((key, index) => keys.indexOf(key) !== index), locale).toEqual([]);
		}
	});

	it('has the same keys in English and Indonesian', () => {
		expect(Object.keys(en).length).toBeGreaterThan(0);
		expect(Object.keys(id).sort()).toEqual(Object.keys(en).sort());
	});

	it('translates every string', () => {
		for (const [key, text] of Object.entries(id)) {
			expect(text.trim(), key).not.toBe('');
		}
	});

	it('keeps every placeholder in the translation', () => {
		for (const [key, text] of Object.entries(en)) {
			expect(placeholders(id[key] ?? ''), key).toEqual(placeholders(text));
		}
	});

	it('avoids lorem ipsum and banned marketing hype words in UI copy', () => {
		const banned = /lorem\s+ipsum|dolor\s+sit\s+amet|\b(magic|magical|effortless|ai-powered)\b/i;
		for (const [locale, messages] of [
			['en', en],
			['id', id],
		] as const) {
			for (const [key, text] of Object.entries(messages)) {
				expect(banned.test(text), `${locale}.${key}: "${text}"`).toBe(false);
			}
		}
	});
});
