import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { contrast, derivePaletteRoles, isColourful, normalizeGoogleFont, sanitizeBrandAndFonts } from './taste_extract_synth.mjs';

const DESIGN_TERMS = new Set(['cta', 'ctas', 'ui', 'ux', 'api', 'faq', 'svg', '3d', '2d', 'ai', 'saas', 'swiss', 'bento', 'japanese', 'scandinavian', 'bauhaus', 'commerce', 'b2b', 'dtc', 'qr', 'hr', 'erp', 'gps', 'sql', 'llm', 'gpu', 'pos', 'css', 'html', 'webgl', 'sdk', 'b', 'f', 'indonesia', 'indonesian', 'asia', 'asian', 'southeast', 'european', 'nordic', 'english']);
const TOO_COMMON_TO_BE_A_NAME = new Set(['the', 'and', 'for', 'app', 'studio', 'design', 'home', 'official', 'website', 'store', 'online', 'your', 'with', 'www', 'com']);
const ERROR_PAGE = /\berror\b|\b40[0-9]\b|\b50[0-9]\b|not found|access denied|just a moment|captcha|attention required|cloudflare ray id/i;
const REFERENCES_NEEDED = 3;
const CLEAR_CONTRAST = 7;
const NAMED_AFTER_COMPANIES = 'reserve-';
const RELEASED_CARD_HEADING = '## Type (closest open fonts)';
const MOST_SECTIONS = 7;

const wordsOf = (text) => String(text || '').match(/[\p{L}\p{N}]+/gu) || [];

export function commonWords(notesByReference) {
	const usedBy = new Map();
	for (const notes of notesByReference) {
		const lowercase = new Set(notes.flatMap(wordsOf).filter((word) => word === word.toLowerCase()));
		for (const word of lowercase) usedBy.set(word, (usedBy.get(word) || 0) + 1);
	}
	return new Set([...usedBy].filter(([, references]) => references >= REFERENCES_NEEDED).map(([word]) => word));
}

function mentions(text, names, common) {
	const words = wordsOf(text).map((word) => word.toLowerCase());
	return names.some((name) => {
		const parts = wordsOf(name).map((part) => part.toLowerCase()).filter((part) => part.length > 2 && !TOO_COMMON_TO_BE_A_NAME.has(part));
		const unusual = parts.filter((part) => !common.has(part));
		if (unusual.length) return unusual.some((part) => words.includes(part));
		return parts.length > 0 && ` ${words.join(' ')} `.includes(` ${parts.join(' ')} `);
	});
}

export function plainNote(note, names, common) {
	const text = String(note || '').replace(/\s*\([^)]*["“”`'‘][^)]*\)/g, '').replace(/\s+/g, ' ').trim();
	const quotesThePage = /["“”`]|(^|\s)['‘]/.test(text);
	const hasUnknownName = wordsOf(text).some((word) => word !== word.toLowerCase() && !common.has(word.toLowerCase()) && !DESIGN_TERMS.has(word.toLowerCase()));
	if (!text || quotesThePage || hasUnknownName || mentions(text, names, common) || sanitizeBrandAndFonts(text) !== text) return '';
	return text;
}

function namesOf(spec, rawDom) {
	const { brand_name, title, source_url } = spec.profile || {};
	const host = source_url ? new URL(source_url).hostname.replace(/^www\./, '').split('.').slice(0, -1).join(' ') : '';
	return [brand_name, String(title || '').split(/[|–—:-]/)[0], rawDom.meta?.ogSiteName, host].filter(Boolean);
}

const titled = (slug) => slug.split('-').map((word) => word[0].toUpperCase() + word.slice(1)).join(' ');

function typeLine(label, sample) {
	if (!sample?.fontSize) return [];
	const weight = sample.fontWeight ? `, weight ${sample.fontWeight}` : '';
	const height = /px$/.test(sample.lineHeight || '') ? `, line height ${sample.lineHeight}` : '';
	return [`- **${label}:** \`${normalizeGoogleFont(sample.fontFamily)}\` at ${sample.fontSize}${weight}${height}`];
}

export function releaseCard({ slug, spec, rawDom }, common) {
	const refuse = (why) => ({ refused: why });
	const names = namesOf(spec, rawDom);
	const opening = rawDom.landmarks?.length <= 2 ? rawDom.landmarks.map(({ heading, copySnippet }) => `${heading} ${copySnippet}`) : [];
	if ([rawDom.meta?.title || '', ...opening].some((text) => ERROR_PAGE.test(text))) return refuse('the page is an error page');
	if (slug.startsWith(NAMED_AFTER_COMPANIES) || mentions(slug.replaceAll('-', ' '), [spec.profile?.brand_name || ''], common)) return refuse('the slug names the company');
	const palette = derivePaletteRoles(rawDom.paletteClusters, rawDom.buttonProbes);
	const measured = new Set((rawDom.paletteClusters || []).map((cluster) => cluster.hex));
	if (!measured.has(palette.ground) || !measured.has(palette.ink) || palette.ground === palette.ink) return refuse('too few measured colours');
	if (contrast(palette.ground, palette.ink) < CLEAR_CONTRAST) return refuse('text and background have too little contrast');
	const bestFor = String(spec.overview?.best_for || '').split(', ').map((phrase) => plainNote(phrase, names, common)).filter(Boolean).join(', ');
	if (!bestFor) return refuse('nothing general to say about what it suits');
	const sections = (spec.page_sections || [])
		.map(({ role, layout_summary }) => ({ role: titled(role || 'section'), note: plainNote(layout_summary, names, common) }))
		.filter(({ note }) => note)
		.slice(0, MOST_SECTIONS);
	if (sections.length < 2) return refuse('too few usable sections');
	const type = [...typeLine('Display', rawDom.typography?.titles?.[0]), ...typeLine('Body', rawDom.typography?.paragraphs?.[0])];
	if (!type.length) return refuse('no measured type');

	const style = plainNote(spec.brand_identity?.style_classification?.primary, names, new Set([...common, ...wordsOf('Editorial Minimalism Minimalist Dark Light Mode Modern Brutalism Neo Technical Developer Storefront Luxury Showcase Portfolio Documentation Tech Playful Corporate Retro')].map((word) => word.toLowerCase())));
	const button = (rawDom.buttonProbes || []).find((probe) => probe.variant === 'primary_cta')?.defaultStyle;
	const radius = /^\d+(\.\d+)?px$/.test(button?.borderRadius || '') ? button.borderRadius : null;
	const token = (name, value, unless) => (value && value !== unless ? [`  --taste-${name}: ${value};`] : []);
	const hasAccent = isColourful(palette.accent);
	const nav = rawDom.topNavigation;

	const card = [
		`# Taste Card: ${titled(slug)}`,
		`- ${style ? `**Style:** ${style} | ` : ''}**Mode:** ${palette.isDark ? 'dark' : 'light'}`,
		`- **Best For:** ${bestFor}`,
		'',
		'## Measured Tokens (`:root`)',
		'```css',
		':root {',
		...token('ground', palette.ground),
		...token('surface', palette.surface, palette.ground),
		...token('ink', palette.ink),
		...token('muted', palette.muted, palette.ink),
		...token('accent', hasAccent && palette.accent),
		...token('radius', radius),
		'}',
		'```',
		...(!hasAccent ? ['This page uses no accent colour: contrast and space carry the hierarchy.'] : []),
		'',
		RELEASED_CARD_HEADING,
		...type,
		'',
		'## Layout, top to bottom',
		...(nav?.height ? [`Navigation bar ${nav.height}px${nav.position === 'sticky' || nav.position === 'fixed' ? ', stays in view' : ''}.`] : []),
		...sections.map(({ role, note }, index) => `${index + 1}. **${role}:** ${note}`),
		'',
	].join('\n');
	return { card };
}

function loadReferences(directory) {
	return fs
		.readdirSync(directory)
		.sort()
		.filter((slug) => fs.existsSync(path.join(directory, slug, 'brand-system.json')))
		.map((slug) => {
			const read = (file) => JSON.parse(fs.readFileSync(path.join(directory, slug, file), 'utf8'));
			return { slug, spec: read('brand-system.json'), rawDom: read('raw-dom.json') };
		});
}

function release(from, to) {
	const references = loadReferences(from);
	const common = commonWords(references.map(({ spec }) => [spec.overview?.best_for || '', ...(spec.page_sections || []).map((section) => section.layout_summary || '')]));
	const refused = {};
	let written = 0;
	let kept = 0;
	for (const reference of references) {
		const file = path.join(to, `${reference.slug}.md`);
		if (fs.existsSync(file) && !fs.readFileSync(file, 'utf8').includes(RELEASED_CARD_HEADING)) {
			kept += 1;
			continue;
		}
		const { card, refused: why } = releaseCard(reference, common);
		if (why) {
			(refused[why] ||= []).push(reference.slug);
			continue;
		}
		fs.writeFileSync(file, card);
		written += 1;
	}
	return { references: references.length, written, kept, refused };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
	const [from, to] = process.argv.slice(2);
	if (!from || !to) throw new Error('Usage: node scripts/taste_release.mjs <references folder> <library references folder>');
	console.log(JSON.stringify(release(from, to), null, 2));
}
