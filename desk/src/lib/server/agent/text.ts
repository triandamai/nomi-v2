// TypeScript ports of the instagram-agent-skill text tools (MIT, see ./skill/LICENSE.md):
// humanize.py (cleaning passes + structural flags) and caption.py (the feed preview and linter).
import slop from './skill/slop.json';

type Rule = { find: string; replace: string };
type Structure = { id: string; regex: string; name: string; fix: string };

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
/** Python's leading (?i) becomes JS's `i` flag; patterns JS can't read are skipped. */
function pyRegex(src: string, extra = ''): RegExp | null {
	let flags = extra;
	let s = src;
	if (s.startsWith('(?i)')) {
		s = s.slice(4);
		flags += 'i';
	}
	try {
		return new RegExp(s, flags);
	} catch {
		return null;
	}
}
const matchCase = (orig: string, rep: string) => (orig[0] && orig[0] === orig[0].toUpperCase() && rep ? rep[0].toUpperCase() + rep.slice(1) : rep);

const INVISIBLE = new RegExp(
	'[' + (slop.invisible as { cp: string }[]).map((i) => '\\u' + i.cp.replace('U+', '').padStart(4, '0').slice(-4)).join('') + '\\u{E0000}-\\u{E007F}\\p{Cf}]',
	'gu',
);
const SPACES = /[   ]/g;
const URL_RE = /https?:\/\/\S+/g;
// Longest phrases first, so "delve into" wins over "delve".
const LEXICON = [...(slop.phrases as Rule[]), ...(slop.words as Rule[])].sort((a, b) => b.find.length - a.find.length);
const STRUCTURES = (slop.structures as Structure[]).map((s) => ({ ...s, re: pyRegex(s.regex, 'g') })).filter((s) => s.re);

export type Humanized = { text: string; changes: string[]; flags: { id: string; name: string; fix: string; match: string }[] };

export function humanize(input: string): Humanized {
	const changes: string[] = [];
	let text = input.replace(SPACES, ' ');
	const inv = text.match(INVISIBLE)?.length ?? 0;
	if (inv) {
		text = text.replace(INVISIBLE, '');
		changes.push(`removed ${inv} invisible character${inv > 1 ? 's' : ''}`);
	}
	if (input.match(SPACES)) changes.push('normalised non-breaking spaces');

	for (const t of slop.typographic as { from: string; to: string; name: string }[]) {
		if (!text.includes(t.from)) continue;
		const n = text.split(t.from).length - 1;
		text = text.split(t.from).join(t.to);
		changes.push(`${t.name} → "${t.to.trim() || t.to}" ×${n}`);
	}
	// What the em dash leaves behind: " , " and ",." and doubled spaces.
	text = text.replace(/\s+,/g, ',').replace(/,\s*([.!?])/g, '$1').replace(/,{2,}/g, ',').replace(/ {2,}/g, ' ');

	// Lexicon, never inside URLs.
	const urls: string[] = [];
	text = text.replace(URL_RE, (u) => `\u0000${urls.push(u) - 1}\u0000`);
	for (const r of LEXICON) {
		const re = new RegExp(`\\b${escape(r.find)}\\b`, 'gi');
		if (!re.test(text)) continue;
		text = text.replace(re, (m) => matchCase(m, r.replace));
		changes.push(`"${r.find}" → ${r.replace ? `"${r.replace}"` : 'removed'}`);
	}
	text = text.replace(/\u0000(\d+)\u0000/g, (_, i) => urls[Number(i)]);
	text = text.replace(/ {2,}/g, ' ').replace(/ +([,.!?])/g, '$1').trim();

	const flags: Humanized['flags'] = [];
	for (const s of STRUCTURES) {
		for (const m of text.matchAll(s.re!)) flags.push({ id: s.id, name: s.name, fix: s.fix, match: m[0].slice(0, 80) });
	}
	return { text, changes, flags };
}

// ---------- caption linter ----------
const LIMIT = 2200;
const TRUNCATE = 125;
const HASHTAG_LIMIT = 5;
const HASHTAG_RE = /(?:^|\s)(#[A-Za-z0-9_]+)/g;
const LINK_RE = /https?:\/\/\S+|\bwww\.\S+|\b[a-z0-9-]+\.(?:com|co|io|net|org|ai|app|id|build)\/\S*/gi;
const EMOJI_RE = /[\u{1F300}-\u{1FAFF}☀-➿←-⇿]/gu;
const FILLER = new Set(['#viral', '#fyp', '#explorepage', '#foryou', '#foryoupage', '#explore', '#trending']);
const ASKS: [RegExp, string][] = [
	[/\bcomment (?:the word |")?[A-Z0-9]{2,}\b/, 'comment a keyword'],
	[/\b(?:dm|message) me\b/i, 'DM me'],
	[/\bsave (?:this|it)\b/i, 'save this'],
	[/\bshare (?:this|it)\b/i, 'share this'],
	[/\bfollow (?:me|for)\b/i, 'follow'],
	[/\blink in (?:my )?bio\b/i, 'link in bio'],
	[/\b(?:swipe|tap) (?:through|left|right|for|to)\b/i, 'swipe or tap'],
	[/\btell me\b|\bwhat would you\b|\bwhich one\b/i, 'answer a question'],
	[/\bkomen(?:tar)? [A-Z0-9]{2,}\b/, 'comment a keyword'],
	[/\bsimpan (?:ini|post ini)\b/i, 'save this'],
];

export type CaptionCheck = { name: string; status: 'PASS' | 'WARN' | 'FAIL'; detail: string };
export function checkCaption(text: string, keywords: string[] = []) {
	const chars = [...text].length;
	const visible = [...text].slice(0, TRUNCATE).join('');
	const firstLine = text.split('\n')[0] ?? '';
	const checks: CaptionCheck[] = [];
	const add = (name: string, status: CaptionCheck['status'], detail: string) => checks.push({ name, status, detail });

	add('LENGTH', chars > LIMIT ? 'FAIL' : 'PASS', `${chars} / ${LIMIT} characters`);
	if ([...firstLine].length > TRUNCATE) add('FIRST LINE', 'WARN', `${[...firstLine].length} characters, so it gets cut at ${TRUNCATE} mid-thought`);
	else add('FIRST LINE', 'PASS', `${[...firstLine].length} characters, fits before the cut`);
	if (/^\s*(#|[\u{1F300}-\u{1FAFF}])/u.test(text)) add('OPENING', 'FAIL', 'Opens with a hashtag or emoji; the first character should be a word.');
	const concrete = (visible.match(/\$\s?\d|\bRp ?\d|\b\d[\d,.]*\b|(?!^)\b[A-Z][a-z]{2,}\b/g) ?? []).length;
	add('HOOK IS CONCRETE', concrete ? 'PASS' : 'WARN', concrete ? `${concrete} numbers or names in the visible window` : 'Nothing concrete before the cut: add a number or a name.');
	const tags = [...text.matchAll(HASHTAG_RE)].map((m) => m[1].toLowerCase());
	const filler = tags.filter((t) => FILLER.has(t));
	if (tags.length > HASHTAG_LIMIT) add('HASHTAGS', 'FAIL', `${tags.length} tags, over Instagram's cap of ${HASHTAG_LIMIT}.`);
	else if (filler.length) add('HASHTAGS', 'WARN', `${filler.join(' ')} describe nothing; cut them.`);
	else add('HASHTAGS', 'PASS', `${tags.length} tag${tags.length === 1 ? '' : 's'}`);
	const links = text.match(LINK_RE) ?? [];
	add('LINKS', links.length ? 'FAIL' : 'PASS', links.length ? 'Captions are not clickable. Put the link in the bio or a DM.' : 'none');
	const asks = [...new Set(ASKS.filter(([re]) => re.test(text)).map(([, n]) => n))];
	add('ONE ASK', asks.length === 1 ? 'PASS' : 'WARN', asks.length === 1 ? `one call to action: ${asks[0]}` : asks.length ? `${asks.length} asks (${asks.join(', ')}); keep one` : 'no call to action');
	const emoji = text.match(EMOJI_RE)?.length ?? 0;
	if (chars && (emoji / chars) * 100 > 4) add('EMOJI', 'WARN', `${emoji} emoji in ${chars} characters; use them as punctuation, not decoration`);
	if (keywords.length) {
		const missing = keywords.filter((k) => !text.toLowerCase().includes(k.toLowerCase()));
		add('SEARCH TERMS', missing.length ? 'WARN' : 'PASS', missing.length ? `${keywords.length - missing.length}/${keywords.length} present. Missing: ${missing.join(', ')}` : `${keywords.length}/${keywords.length} present`);
	}
	return { visible, truncated: chars > TRUNCATE, checks, ready: !checks.some((c) => c.status === 'FAIL') };
}
