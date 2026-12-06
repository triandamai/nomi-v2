import { describe, expect, it } from 'vitest';
import { deckOutline, latestDeck, slideSrc } from './deck';
import type { StudioPreview } from './designStudio';

const html = `<html><body><div class="deck">
<section class="slide" data-design-id="cover"><h1>Warung Bu Sri</h1><aside class="notes">Say hello. Point at the stall.</aside></section>
<section class="slide intro"><h2>The <em>morning</em> queue</h2><p>Forty cups</p><div class="speaker-notes">Pause here.</div></section>
<section class="slide"><p>No heading</p></section>
<section class="not-a-slide"><h1>x</h1></section>
</div></body></html>`;

describe('a deck Sora made', () => {
	it('reads its slides in order: each one’s title and speaker notes, as plain text', () => {
		expect(deckOutline(html)).toEqual([
			{ title: 'Warung Bu Sri', notes: 'Say hello. Point at the stall.' },
			{ title: 'The morning queue', notes: 'Pause here.' },
			{ title: '', notes: '' },
		]);
		expect(deckOutline('<html></html>')).toEqual([]);
	});

	it('is the chat’s newest deck version', () => {
		const preview = (version: number, kind?: StudioPreview['kind']) => ({ version, kind, title: `v${version}`, preview_token: `t${version}` }) as StudioPreview;
		expect(latestDeck([preview(1, 'deck'), preview(3, 'design'), preview(2, 'deck')])?.version).toBe(2);
		expect(latestDeck([preview(1, 'design')])).toBeNull();
	});

	it('shows one slide alone through the deck runtime’s preview mode, which counts from 1', () => {
		expect(slideSrc('abc', 0)).toBe('/design-preview/abc/index.html?preview=1');
		expect(slideSrc('abc', 2)).toBe('/design-preview/abc/index.html?preview=3');
	});
});
