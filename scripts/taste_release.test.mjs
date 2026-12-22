import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { derivePaletteRoles } from './taste_extract_synth.mjs';
import { commonWords, plainNote, releaseCard } from './taste_release.mjs';

const cluster = (hex, role, areaRatio) => ({ hex, role, areaRatio });
const words = new Set(
	'the a of on with in and left aligned headline beside product photo three column grid cards white canvas full bleed hero speakers clinics booking pages calm schedule rows under button pair clear try it free log'.split(' '),
);

const reference = (over = {}) => ({
	slug: 'calm-clinic-booking',
	spec: {
		profile: { brand_name: 'Halodoc', title: 'Halodoc', source_url: 'https://www.halodoc.com/', industry: 'Healthcare' },
		overview: { best_for: 'clinics, booking pages, calm schedule rows' },
		brand_identity: { style_classification: { primary: 'Editorial Minimalism' } },
		page_sections: [
			{ role: 'navigation', layout_summary: 'Halodoc logo left.' },
			{ role: 'hero', layout_summary: 'Left-aligned headline beside a product photo.' },
			{ role: 'section', layout_summary: 'Three-column grid of cards on white.' },
			{ role: 'section', layout_summary: 'Three column grid with the "Buat janji" button.' },
		],
		...over.spec,
	},
	rawDom: {
		meta: { title: 'Halodoc', ogSiteName: 'Halodoc' },
		paletteClusters: [cluster('#ffffff', 'ground', 0.8), cluster('#1a1a1a', 'ink', 0.1), cluster('#e0004d', 'ink', 0.02)],
		typography: {
			titles: [{ fontFamily: 'Nunito Sans', fontSize: '48px', fontWeight: '600', lineHeight: '56px' }],
			paragraphs: [{ fontFamily: 'Nunito Sans', fontSize: '16px' }],
		},
		buttonProbes: [],
		topNavigation: { height: 72, position: 'sticky' },
		...over.rawDom,
	},
});

describe('a palette holds only colours that were on the page', () => {
	it('takes the most colourful measured colour as the accent when none was marked', () => {
		const palette = derivePaletteRoles([cluster('#000000', 'ground', 0.64), cluster('#ffffff', 'ink', 0.2), cluster('#333333', 'ink', 0.15), cluster('#44d62c', 'ink', 0.0003)]);
		assert.equal(palette.accent, '#44d62c');
	});

	it('never takes the browser’s own link blue for a brand colour', () => {
		const unstyled = cluster('#0000ee', 'ink', 0.05);
		assert.equal(derivePaletteRoles([cluster('#ffffff', 'ground', 0.9), cluster('#111111', 'ink', 0.05), unstyled, cluster('#ff7a00', 'surface', 0.01)]).accent, '#ff7a00');
		const plain = derivePaletteRoles([cluster('#ffffff', 'ground', 0.9), unstyled, cluster('#111111', 'ink', 0.02)]);
		assert.deepEqual([plain.ink, plain.accent], ['#111111', '#111111']);
	});

	it('uses the text colour on a page without any colour, instead of a made-up blue', () => {
		const palette = derivePaletteRoles([cluster('#ffffff', 'ground', 0.99), cluster('#000000', 'ink', 0.01)]);
		assert.deepEqual([palette.accent, palette.muted, palette.surface], ['#000000', '#000000', '#ffffff']);
	});

	it('uses a measured in-between grey for quiet text', () => {
		const palette = derivePaletteRoles([cluster('#ffffff', 'ground', 0.9), cluster('#171717', 'ink', 0.05), cluster('#4d4d4d', 'ink', 0.02), cluster('#f5f5f5', 'surface', 0.03)]);
		assert.deepEqual([palette.ink, palette.muted, palette.surface], ['#171717', '#4d4d4d', '#f5f5f5']);
	});

	it('picks text that can be read on the background', () => {
		const palette = derivePaletteRoles([cluster('#ffffff', 'ground', 0.8), cluster('#fdf0d5', 'ink', 0.1), cluster('#11651f', 'ink', 0.05), cluster('#222222', 'surface', 0.01)]);
		assert.equal(palette.ink, '#11651f');
	});

	it('does not call a bold band of colour, or one the text cannot be read on, a surface', () => {
		const onto = (surface) => derivePaletteRoles([cluster('#ffffff', 'ground', 0.8), cluster('#111111', 'ink', 0.1), cluster(surface, 'surface', 0.1)]).surface;
		assert.equal(onto('#3d2bff'), '#ffffff');
		assert.equal(onto('#0a2540'), '#ffffff');
		assert.equal(onto('#f5f5f4'), '#f5f5f4');
	});

	it('trusts the main button over a near-white marked as the accent', () => {
		const clusters = [cluster('#ffffff', 'ground', 0.6), cluster('#000000', 'ink', 0.15), cluster('#f8fafd', 'accent', 0.05), cluster('#ff7a00', 'surface', 0.01)];
		const buttons = [{ variant: 'primary_cta', defaultStyle: { backgroundColor: 'rgb(83, 58, 253)' } }];
		assert.equal(derivePaletteRoles(clusters, buttons).accent, '#533afd');
		assert.equal(derivePaletteRoles(clusters, []).accent, '#ff7a00');
	});

	it('keeps an accent the page marked', () => {
		const palette = derivePaletteRoles([cluster('#08090a', 'ground', 0.9), cluster('#f7f8f8', 'ink', 0.05), cluster('#5e6ad2', 'accent', 0.02), cluster('#ff0000', 'surface', 0.01)]);
		assert.equal(palette.accent, '#5e6ad2');
	});
});

describe('a note is kept only when it could describe any product', () => {
	it('keeps a plain layout note', () => {
		assert.equal(plainNote('Left-aligned headline beside a product photo.', ['Halodoc'], words), 'Left-aligned headline beside a product photo.');
	});

	it('drops notes with the company, page copy, a link or a name nobody else uses', () => {
		assert.equal(plainNote('Halodoc headline on white.', ['Halodoc'], words), '');
		assert.equal(plainNote('halodoc headline on white.', ['Halodoc'], words), '');
		assert.equal(plainNote('Headline with the "Buat janji" button.', [], words), '');
		assert.equal(plainNote('Cards on the shop.example.com grid.', [], words), '');
		assert.equal(plainNote('Three column grid with Sembrani speakers.', [], words), '');
		assert.equal(plainNote('Stripe cards on white.', [], words), '');
	});

	it('leaves out page copy given in brackets and keeps the rest', () => {
		assert.equal(plainNote('Headline with a button pair (`Try it free`, `Log in`) on white.', [], words), 'Headline with a button pair on white.');
	});

	it('only treats the unusual part of a company name as the name', () => {
		assert.equal(plainNote('Product photo on white.', ['Ippodo Photo'], words), 'Product photo on white.');
		assert.equal(plainNote('Ippodo photo on white.', ['Ippodo Photo'], words), '');
		assert.equal(plainNote('Calm rows on white.', ['Calm'], words), '', 'a one-word company called by a common word');
	});

	it('learns common words from notes about several references', () => {
		const learnt = commonWords([['a hero grid'], ['the hero sembrani'], ['one hero grid'], ['a grid']]);
		assert.ok(learnt.has('hero') && learnt.has('grid'));
		assert.ok(!learnt.has('sembrani'));
	});
});

describe('a released card', () => {
	it('names no company and holds the measured values', () => {
		const { card } = releaseCard(reference(), words);
		assert.ok(card.startsWith('# Taste Card: Calm Clinic Booking\n- **Style:** Editorial Minimalism | **Mode:** light\n- **Best For:** clinics, booking pages, calm schedule rows\n'), card);
		assert.ok(!/halodoc|buat janji|http/i.test(card), card);
		assert.ok(card.includes('--taste-accent: #e0004d;'), card);
		assert.ok(card.includes('1. **Hero:** Left-aligned headline beside a product photo.\n2. **Section:** Three-column grid of cards on white.'), card);
		assert.ok(card.includes('48px') && card.includes('weight 600') && card.includes('16px'), card);
	});

	it('keeps the general part of what it suits', () => {
		const { card } = releaseCard(reference({ spec: { overview: { best_for: 'Indonesian F&B booking pages, Halodoc partners, clear QR rows' } } }), words);
		assert.ok(card.includes('- **Best For:** Indonesian F&B booking pages, clear QR rows\n'), card);
	});

	it('leaves out what was not measured instead of filling it in', () => {
		const { card } = releaseCard(reference({ rawDom: { paletteClusters: [cluster('#ffffff', 'ground', 0.9), cluster('#1a1a1a', 'ink', 0.1)] } }), words);
		assert.ok(!card.includes('--taste-accent') && !card.includes('--taste-muted') && !card.includes('--taste-surface') && !card.includes('--taste-radius'), card);
		assert.ok(card.includes('no accent colour'), card);
	});

	it('names the accent when the text itself carries the colour', () => {
		const { card } = releaseCard(reference({ rawDom: { paletteClusters: [cluster('#ffffff', 'ground', 0.9), cluster('#3c2a82', 'ink', 0.1)] } }), words);
		assert.ok(card.includes('--taste-accent: #3c2a82;') && !card.includes('no accent colour'), card);
	});

	it('refuses a page that is an error, has too little to learn from, or names the company in its slug', () => {
		assert.match(releaseCard(reference({ rawDom: { meta: { title: 'Cloudflare (Error 1000)' } } }), words).refused, /error page/);
		assert.match(releaseCard(reference({ rawDom: { landmarks: [{ heading: '', copySnippet: 'Cloudflare Ray ID: a6c54 · Your IP' }] } }), words).refused, /error page/);
		assert.match(releaseCard(reference({ rawDom: { landmarks: [{ heading: 'Error 1006', copySnippet: 'Access denied. What happened?' }] } }), words).refused, /error page/);
		assert.match(releaseCard(reference({ rawDom: { paletteClusters: [cluster('#6b6b6b', 'ground', 0.7), cluster('#ffffff', 'ink', 0.3)] } }), words).refused, /contrast/);
		assert.match(releaseCard(reference({ rawDom: { paletteClusters: [cluster('#ffffff', 'ground', 1)] } }), words).refused, /colours/);
		assert.match(releaseCard(reference({ spec: { page_sections: [{ role: 'hero', layout_summary: 'Halodoc hero.' }] } }), words).refused, /sections/);
		assert.match(releaseCard({ ...reference(), slug: 'halodoc-booking' }, words).refused, /slug/);
		assert.match(releaseCard({ ...reference(), slug: 'reserve-clinic-jobs' }, words).refused, /slug/);
	});
});
