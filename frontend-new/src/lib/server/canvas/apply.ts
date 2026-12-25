import MagicString from 'magic-string';
import type { Place } from '$lib/canvas/bridge';
import type { Change, Edit, Refused, Why } from '$lib/canvas/edits';
import { choiceOf, type StyleId } from '$lib/canvas/styles';
import type { ThemeSet } from '$lib/canvas/theme';
import { changeClasses } from './classes';
import { type Attribute, isPiece, languageOf, type Part, type Piece, readerFor, shown, type Span, type Words } from './code';
import { type Found, isInside, locate, offsetOf, partAt, type ReadFile, type Source, Sources, type Spot } from './locate';
import { changeTheme, findTheme } from './theme';

export type ChangedFile = { content: string; before: string; what: string[] };
export type Changed = { files: Map<string, ChangedFile>; saved: string[]; refused: Refused[] };

type Draft = { source: Source; magic: MagicString; classes: Map<Part, string[]>; styles: Map<Part, string>; late: (() => void)[]; what: string[]; edits: string[] };
type Target = { source: Source; piece: Piece };
type PartEdit = Edit & { change: Exclude<Change, { kind: 'theme' }> };
type Step = { source: Source; do: (draft: Draft) => void; late?: boolean };

export const isWhy = (value: unknown): value is Why => typeof value === 'string';

function sameSaying(source: Source, text: string): Target | null {
	const same = source.code.literals.filter((piece) => shown(piece.text) === text);
	return same.length === 1 ? { source, piece: same[0] } : null;
}

async function comesFrom(sources: Sources, source: Source, name: string | null, usedAt: Spot[], text: string): Promise<Target | Why> {
	const [use, ...further] = usedAt;
	const user = name && use ? await sources.open(use.path) : null;
	if (name && use && user && !isWhy(user)) {
		const part = partAt(user, use, '', null);
		const given = name === 'children' ? part?.words : wordsIn(part?.attributes.get(name));
		if (isPiece(given)) return shown(given.text) === text ? { source: user, piece: given } : 'changed';
		if (given) return comesFrom(sources, user, given === 'data' ? null : given.from, further, text);
	}
	return sameSaying(source, text) ?? 'from_data';
}

function wordsIn(attribute: Attribute | undefined): Words {
	if (!attribute) return null;
	if (attribute.fixed && attribute.pieces.length === 1) return attribute.pieces[0];
	return attribute.from ? { from: attribute.from } : 'data';
}

export async function textTarget(sources: Sources, { source, part, usedAt }: Found, text: string): Promise<Target | Why> {
	if (part.words === null) return 'not_supported';
	if (isPiece(part.words)) return shown(part.words.text) === text ? { source, piece: part.words } : 'changed';
	return comesFrom(sources, source, part.words === 'data' ? null : part.words.from, usedAt, text);
}

export async function addressTarget(sources: Sources, { source, part, usedAt }: Found, name: 'src' | 'href', from: string | null): Promise<Target | Why> {
	const words = wordsIn(part.attributes.get(name));
	if (words === null) return 'not_supported';
	if (isPiece(words)) return from === null || words.text === from ? { source, piece: words } : 'changed';
	return from ? comesFrom(sources, source, words === 'data' ? null : words.from, usedAt, from) : 'from_data';
}

const put = ({ magic }: Draft, piece: Piece, text: string) => (piece.start === piece.end ? magic.appendLeft(piece.start, piece.write(text)) : magic.overwrite(piece.start, piece.end, piece.write(text)));

function setAttribute(draft: Draft, part: Part, name: string, value: string): void {
	const known = part.attributes.get(name);
	const piece = known?.fixed && known.pieces.length === 1 ? known.pieces[0] : null;
	if (piece) put(draft, piece, value);
	else if (!known) draft.magic.appendLeft(part.nameEnd, ` ${draft.source.code.attribute(name, value)}`);
}

export function styleStep(source: Source, part: Part, change: Extract<Change, { kind: 'style' }>, tailwind: boolean, colours: string[]): Step | Why {
	for (const id of ['color', 'background'] as const) {
		const value = change.set[id];
		if (value && !value.startsWith('#') && !colours.includes(value)) return 'not_supported';
	}
	const name = tailwind ? source.code.classAttribute : 'style';
	const known = part.attributes.get(name);
	if (known && known.pieces.length === 0 && !known.fixed) return 'not_supported';
	if (tailwind) return { source, do: (draft) => dress(draft, part, known, change) };
	const css = inlineCss(change);
	if (!css || source.code.classAttribute === 'className' || (known && !known.fixed)) return 'not_supported';
	return { source, do: (draft) => draft.styles.set(part, mergeCss(draft.styles.get(part) ?? known?.pieces[0]?.text ?? '', css)) };
}

function dress(draft: Draft, part: Part, known: Attribute | undefined, { set, screens, shape }: Extract<Change, { kind: 'style' }>): void {
	const texts = draft.classes.get(part) ?? known?.pieces.map((piece) => piece.text) ?? [''];
	const first = Math.max(0, texts.findIndex((text) => text.trim()));
	draft.classes.set(part, texts.map((text, index) => changeClasses(text, set, screens, shape, index === first)));
}

function inlineCss({ set, screens, shape }: Extract<Change, { kind: 'style' }>): Record<string, string> | null {
	if (screens !== 'all') return null;
	const css = Object.entries(set).map(([id, value]) => (value === null ? {} : choiceOf(id as StyleId, value)?.css(shape)));
	const all = Object.assign({}, ...css) as Record<string, string>;
	return css.includes(undefined) || Object.keys(all).some((name) => name.startsWith('--')) ? null : all;
}

function mergeCss(style: string, css: Record<string, string>): string {
	const kept = new Map(
		style
			.split(/;(?![^(]*\))/)
			.map((rule) => rule.trim())
			.filter(Boolean)
			.map((rule) => [rule.slice(0, rule.indexOf(':')).trim(), rule.slice(rule.indexOf(':') + 1).trim()] as const),
	);
	for (const [name, value] of Object.entries(css)) kept.set(name, value);
	return [...kept].map(([name, value]) => `${name}: ${value}`).join('; ');
}

function leadOf(text: string, start: number): number {
	let at = start;
	while (at > 0 && /\s/.test(text[at - 1])) at--;
	return at;
}

function pastIn(source: Source, part: Part, past: Place | null): Span | undefined {
	if (!past || !('line' in past)) return undefined;
	const spots = [past, ...(past.usedAt ?? [])].filter((spot) => spot.path === source.path).map((spot) => offsetOf(source.text, spot));
	return part.neighbours.find((one) => spots.some((spot) => spot >= one.start && spot < one.end));
}

function orderStep(source: Source, part: Part, change: Extract<Change, { kind: 'move' | 'copy' | 'remove' }>): Step | Why {
	if (!part.loose || part.repeated) return 'not_supported';
	const lead = leadOf(source.text, part.start);
	if (change.kind === 'remove') return { source, late: true, do: ({ magic }) => void magic.remove(lead, part.end) };
	if (change.kind === 'copy') return { source, late: true, do: ({ magic }) => void magic.appendLeft(part.end, source.text.slice(lead, part.start) + magic.slice(part.start, part.end)) };
	const at = part.neighbours.findIndex((one) => one.start === part.start);
	const past = pastIn(source, part, change.past ?? null);
	const target = past ?? part.neighbours[Math.min(part.neighbours.length - 1, Math.max(0, at + change.steps))];
	if (!target || target.start === part.start) return 'not_supported';
	const to = target.start > part.start ? target.end : leadOf(source.text, target.start);
	return { source, late: true, do: ({ magic }) => void magic.move(lead, part.end, to) };
}

async function stepFor(sources: Sources, { at, tag, change }: PartEdit, tailwind: (source: Source) => Promise<boolean>, colours: string[]): Promise<Step | Why> {
	const found = await locate(sources, at, tag, change.kind === 'text' ? change.from : null);
	if (isWhy(found)) return found;
	const { source, part } = found;
	switch (change.kind) {
		case 'text': {
			const target = await textTarget(sources, found, change.from);
			return isWhy(target) ? target : { source: target.source, do: (draft) => void put(draft, target.piece, change.to) };
		}
		case 'link': {
			const target = await addressTarget(sources, found, 'href', change.from);
			return isWhy(target) ? target : { source: target.source, do: (draft) => void put(draft, target.piece, change.to) };
		}
		case 'image': {
			const target = await addressTarget(sources, found, 'src', change.from);
			if (isWhy(target)) return target;
			return {
				source: target.source,
				do: (draft) => {
					put(draft, target.piece, change.to);
					if (target.source !== source) return;
					if (change.alt !== null) setAttribute(draft, part, 'alt', change.alt);
					const sizes = part.attributes.get('srcset') ?? part.attributes.get('srcSet');
					if (sizes) draft.magic.remove(leadOf(source.text, sizes.start), sizes.end);
				},
			};
		}
		case 'style':
			return styleStep(source, part, change, await tailwind(source), colours);
		default:
			return orderStep(source, part, change);
	}
}

const SCREEN_WORDS = { all: '', phone: ', on phones only', large: ', on larger screens only' };

function sayTheme({ colours, radius, body, heading }: ThemeSet): string {
	const said = Object.entries(colours ?? {}).map(([name, { light, dark }]) => `${name} ${light}${dark ? ` (dark ${dark})` : ''}`);
	return [...said, ...(radius ? [`corners ${radius}`] : []), ...(body ? [`font ${body}`] : []), ...(heading ? [`heading font ${heading}`] : [])].join(', ');
}

function sayWhat({ tag, change }: Edit): string {
	switch (change.kind) {
		case 'text':
			return `the text "${change.from}" is now "${change.to}"`;
		case 'image':
			return `the picture is now ${change.to}`;
		case 'link':
			return `the link of <${tag}> now goes to ${change.to}`;
		case 'theme':
			return `the theme: ${sayTheme(change.set)}`;
		case 'style':
			return `the look of <${tag}>: ${Object.entries(change.set).map(([id, value]) => `${id} ${value ?? 'the same on every screen'}`).join(', ')}${SCREEN_WORDS[change.screens]}`;
		case 'move':
			return `<${tag}> moved ${Math.abs(change.steps)} ${change.steps > 0 ? 'down' : 'up'}`;
		case 'copy':
			return `<${tag}> was copied`;
		case 'remove':
			return `<${tag}> was removed`;
	}
}

function finish({ source, magic, classes, styles, late }: Draft): string {
	for (const [part, texts] of classes) {
		const known = part.attributes.get(source.code.classAttribute);
		if (known?.pieces.length) known.pieces.forEach((piece, index) => texts[index] !== piece.text && put({ magic } as Draft, piece, texts[index]));
		else if (known) magic.overwrite(known.start, known.end, source.code.attribute(source.code.classAttribute, texts.join(' ')));
		else if (texts.join('').trim()) magic.appendLeft(part.nameEnd, ` ${source.code.attribute(source.code.classAttribute, texts.join(' '))}`);
	}
	for (const [part, style] of styles) setAttribute({ source, magic } as Draft, part, 'style', style);
	late.forEach((step) => step());
	return magic.toString();
}

async function stillReads(path: string, content: string): Promise<boolean> {
	const language = languageOf(path);
	return language !== null && readerFor(language)(content).then(() => true, () => false);
}

const USES_TAILWIND = /tailwindcss/;

export function tailwindIn(read: ReadFile): (source: Source) => Promise<boolean> {
	let installed: Promise<boolean> | null = null;
	return async (source) => USES_TAILWIND.test(source.text) || (installed ??= read('package.json').then((text) => USES_TAILWIND.test(text ?? '')));
}

async function changeThemes(edits: Edit[], read: ReadFile, changed: Changed): Promise<void> {
	for (const { id, at, tag, change } of edits) {
		if (change.kind !== 'theme') continue;
		const path = 'path' in at && at.path.endsWith('.css') && isInside(at.path) ? at.path : null;
		const known = path === null ? undefined : changed.files.get(path);
		const before = path === null ? null : (known?.content ?? (await read(path)));
		const theme = path !== null && before !== null ? await findTheme([path], async () => before) : null;
		const content = theme && before !== null ? changeTheme(before, theme, change.set) : null;
		if (path === null || before === null || content === null) {
			changed.refused.push({ id, why: path === null ? 'not_supported' : 'changed' });
			continue;
		}
		if (content !== before) changed.files.set(path, { content, before: known?.before ?? before, what: [...(known?.what ?? []), sayWhat({ id, at, tag, change })] });
		changed.saved.push(id);
	}
}

const isPart = (edit: Edit): edit is PartEdit => edit.change.kind !== 'theme';

export async function changeFiles(edits: Edit[], read: ReadFile, colours: string[]): Promise<Changed> {
	const sources = new Sources(read);
	const drafts = new Map<string, Draft>();
	const refused: Refused[] = [];
	const tailwind = tailwindIn(read);

	for (const edit of edits.filter(isPart)) {
		const step = await stepFor(sources, edit, tailwind, colours);
		if (isWhy(step)) {
			refused.push({ id: edit.id, why: step });
			continue;
		}
		const { source } = step;
		const draft: Draft = drafts.get(source.path) ?? { source, magic: new MagicString(source.text), classes: new Map(), styles: new Map(), late: [], what: [], edits: [] };
		drafts.set(source.path, draft);
		if (step.late) draft.late.push(() => step.do(draft));
		else step.do(draft);
		draft.what.push(sayWhat(edit));
		draft.edits.push(edit.id);
	}

	const files = new Map<string, ChangedFile>();
	const saved: string[] = [];
	for (const [path, draft] of drafts) {
		const content = await Promise.resolve().then(() => finish(draft)).catch(() => null);
		if (content === null || !(await stillReads(path, content))) {
			refused.push(...draft.edits.map((id) => ({ id, why: 'not_supported' as const })));
			continue;
		}
		if (content !== draft.source.text) files.set(path, { content, before: draft.source.text, what: draft.what });
		saved.push(...draft.edits);
	}
	const changed = { files, saved, refused };
	await changeThemes(edits, read, changed);
	return changed;
}
