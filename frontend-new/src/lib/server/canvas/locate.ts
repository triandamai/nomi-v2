import type { Place } from '$lib/canvas/bridge';
import type { Why } from '$lib/canvas/edits';
import { type Code, isPiece, languageOf, type Part, readerFor, shown } from './code';
import { startOfNode } from './code/html';

export type ReadFile = (path: string) => Promise<string | null>;
export type Source = { path: string; text: string; code: Code };
export type Spot = { path: string; line: number; column: number };
export type Found = { source: Source; part: Part; usedAt: Spot[] };

const OUTSIDE = /(^|\/)\.|(^|\/)node_modules\/|\\|^\/|\/\/|[\u0000-\u001f]/;
export const isInside = (path: string): boolean => path.length > 0 && path.length <= 300 && !OUTSIDE.test(path);

export function pageFiles(page: string): string[] {
	const path = decodeURI(page.split(/[?#]/)[0]).replace(/^\/+/, '');
	if (/\.html?$/i.test(path)) return [path];
	const folder = path.replace(/\/+$/, '');
	return folder ? [`${folder}.html`, `${folder}/index.html`] : ['index.html'];
}

export class Sources {
	private kept = new Map<string, Promise<Source | Why>>();

	constructor(private readonly read: ReadFile) {}

	open(path: string): Promise<Source | Why> {
		const known = this.kept.get(path);
		if (known) return known;
		const opened = this.load(path);
		this.kept.set(path, opened);
		return opened;
	}

	private async load(path: string): Promise<Source | Why> {
		const language = isInside(path) ? languageOf(path) : null;
		if (!language) return 'not_supported';
		const text = await this.read(path);
		if (text === null) return 'changed';
		try {
			return { path, text, code: await readerFor(language)(text) };
		} catch {
			return 'not_supported';
		}
	}
}

const isPlainTag = (tag: string) => /^[a-z][a-z0-9-]*$/.test(tag) || /^h[1-6]$/.test(tag);
const fits = (part: Part, tag: string) => !isPlainTag(part.tag) || part.tag === tag.toLowerCase();
const says = (part: Part, text: string | null) => text !== null && isPiece(part.words) && shown(part.words.text) === text;

export function offsetOf(text: string, { line, column }: Spot): number {
	let start = 0;
	for (let row = 1; row < line; row++) {
		const next = text.indexOf('\n', start);
		if (next < 0) return text.length;
		start = next + 1;
	}
	return start + column;
}

const only = (parts: Part[]): Part | null => (parts.length === 1 ? parts[0] : null);

export function partAt(source: Source, spot: Spot, tag: string, text: string | null): Part | null {
	const { parts } = source.code;
	const at = offsetOf(source.text, spot);
	const exact = parts.find((part) => part.start === at && fits(part, tag));
	if (exact && (text === null || !isPiece(exact.words) || says(exact, text))) return exact;
	const moved = text === null ? null : only(parts.filter((part) => fits(part, tag) && says(part, text)));
	if (moved || exact) return moved ?? exact ?? null;
	const lineStart = offsetOf(source.text, { ...spot, column: 0 });
	const lineEnd = offsetOf(source.text, { ...spot, line: spot.line + 1, column: 0 });
	return only(parts.filter((part) => part.start >= lineStart && part.start < lineEnd && part.tag === tag));
}

async function onPage(sources: Sources, page: string, nodes: number[], tag: string, text: string | null): Promise<Found | Why> {
	for (const path of pageFiles(page)) {
		const source = await sources.open(path);
		if (typeof source === 'string') continue;
		const start = await startOfNode(source.text, nodes);
		const { parts } = source.code;
		const exact = parts.find((part) => part.start === start && part.tag === tag);
		const part = exact && (text === null || says(exact, text)) ? exact : (only(parts.filter((one) => one.tag === tag && says(one, text))) ?? exact);
		return part ? { source, part, usedAt: [] } : 'from_data';
	}
	return 'not_supported';
}

export async function locate(sources: Sources, at: Place, tag: string, text: string | null): Promise<Found | Why> {
	if ('nodes' in at) return onPage(sources, at.page, at.nodes, tag, text);
	const source = await sources.open(at.path);
	if (typeof source === 'string') return source;
	if ('line' in at) {
		const part = partAt(source, at, tag, text);
		return part ? { source, part, usedAt: at.usedAt ?? [] } : 'changed';
	}
	const { find } = at;
	const seen = new Set(find.classes.split(/\s+/));
	const alike = source.code.parts.filter((part) => fits(part, find.tag) && (part.attributes.get('class')?.pieces ?? []).every((piece) => piece.text.split(/\s+/).every((name) => !name || seen.has(name))));
	const dressed = find.classes ? alike.filter((part) => part.attributes.has('class')) : alike;
	const possible = dressed.filter((one) => one.tag === find.tag && !isPiece(one.words));
	const part = only(dressed) ?? only(dressed.filter((one) => says(one, shown(find.text)))) ?? only(possible) ?? only(alike);
	return part ? { source, part, usedAt: [] } : alike.length > 1 ? 'not_supported' : 'changed';
}
