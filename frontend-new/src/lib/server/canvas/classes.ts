import type { StyleSet } from '$lib/canvas/edits';
import { choiceOf, STYLE_IDS, type Screens, type Shape, type StyleId } from '$lib/canvas/styles';

const PREFIX: Record<Screens, string> = { all: '', phone: 'max-md:', large: 'md:' };
const LARGE = /^(sm|md|lg|xl|2xl|min-\[.+\])$/;
const SMALL = /^max-(sm|md|lg|xl|2xl|\[.+\])$/;
const LENGTH = /^\[(length:|-?[\d.]+(px|rem|em|%|vw|vh|ch)|calc\(|clamp\()/;
const TEXT_SIZE = /^text-(xs|sm|base|lg|xl|\dxl)(\/.+)?$/;
const TEXT_ALIGN = /^text-(left|center|right|justify|start|end)$/;
const TEXT_OTHER = /^text-(wrap|nowrap|balance|pretty|ellipsis|clip|opacity-.+|shadow.*)$/;
const BACKGROUND_OTHER = /^bg-(cover|contain|auto|fixed|local|scroll|center|top|bottom|left|right|repeat.*|no-repeat|clip-.+|origin-.+|blend-.+|opacity-.+|\[url.+|\[length.+|size-.+|position-.+)$/;

const isSize = (name: string) => TEXT_SIZE.test(name) || (name.startsWith('text-[') && LENGTH.test(name.slice(5)));

const GROUPS: Record<StyleId, (name: string) => boolean> = {
	size: isSize,
	align: (name) => TEXT_ALIGN.test(name),
	color: (name) => name.startsWith('text-') && !isSize(name) && !TEXT_ALIGN.test(name) && !TEXT_OTHER.test(name),
	background: (name) => (name.startsWith('bg-') && !BACKGROUND_OTHER.test(name)) || /^(from|via|to)-/.test(name),
	weight: (name) => /^font-(thin|extralight|light|normal|medium|semibold|bold|extrabold|black|\[\d+\])$/.test(name),
	radius: (name) => /^rounded(-.+)?$/.test(name),
	padding: (name) => /^p[xytrblse]?-/.test(name),
	gap: (name) => /^(gap|gap-[xy]|space-[xy])-/.test(name),
	border: (name) => /^border(-[xytrblse])?(-(\d+|\[[\d.]+px\]))?$/.test(name),
	show: (name) => name === 'hidden',
};

type Token = { text: string; name: string; variants: string[] };

function read(text: string): Token {
	const variants: string[] = [];
	let depth = 0;
	let from = 0;
	for (let at = 0; at < text.length; at++) {
		if (text[at] === '[' || text[at] === '(') depth++;
		else if (text[at] === ']' || text[at] === ')') depth--;
		else if (text[at] === ':' && depth === 0) {
			variants.push(text.slice(from, at));
			from = at + 1;
		}
	}
	return { text, name: text.slice(from).replace(/^!|!$/g, ''), variants };
}

const sized = (variant: string) => LARGE.test(variant) || SMALL.test(variant);
const COLOURED: ReadonlySet<StyleId> = new Set(['color', 'background']);
const tokensOf = (classes: string): Token[] => classes.split(/\s+/).filter(Boolean).map(read);

function isReplaced(token: Token, id: StyleId, screens: Screens, value: string | null): boolean {
	if (!GROUPS[id](token.name)) return false;
	const { variants } = token;
	const here = screens === 'phone' ? SMALL : LARGE;
	if (value === null) return variants.some((one) => (screens === 'all' ? sized(one) : here.test(one)));
	if (screens !== 'all') return variants.length === 1 && here.test(variants[0]);
	return variants.every((one) => sized(one) || (COLOURED.has(id) && (one === 'dark' || one === 'hover')));
}

function without(classes: string, gone: (token: Token) => boolean, instead: string): { classes: string; placed: boolean } {
	const pieces = classes.split(/(\s+)/);
	let placed = false;
	for (let at = 0; at < pieces.length; at++) {
		if (!pieces[at].trim() || !gone(read(pieces[at]))) continue;
		pieces[at] = placed ? '' : instead;
		placed ||= instead !== '';
		if (pieces[at]) continue;
		if (at > 1) pieces[at - 1] = '';
		else if (at + 1 < pieces.length) pieces[at + 1] = '';
	}
	return { classes: pieces.join(''), placed };
}

export function changeClasses(classes: string, set: StyleSet, screens: Screens, shape: Shape, adding = true): string {
	let result = classes;
	for (const id of STYLE_IDS) {
		const value = set[id];
		if (value === undefined) continue;
		const names = value === null || !adding ? [] : (choiceOf(id, value)?.classes(shape) ?? []);
		const added = names.map((name) => `${PREFIX[screens]}${name}`).join(' ');
		const fixedHeight = (token: Token) => names.includes('h-auto') && token.variants.length === 0 && token.name.startsWith('h-');
		const swapped = without(result, (token) => isReplaced(token, id, screens, value) || fixedHeight(token), added);
		result = swapped.placed || !added ? swapped.classes : `${swapped.classes}${/\S$/.test(swapped.classes) ? ' ' : ''}${added}`;
	}
	return result;
}

export function differs(classes: string): StyleId[] {
	const tokens = tokensOf(classes);
	return STYLE_IDS.filter((id) => tokens.some((token) => token.variants.some(sized) && GROUPS[id](token.name)));
}
