export type Span = { start: number; end: number };
export type Piece = Span & { text: string; write: (text: string) => string };
export type Attribute = Span & { pieces: Piece[]; fixed: boolean; from: string | null };
export type Words = Piece | { from: string } | 'data' | null;

export type Part = Span & {
	tag: string;
	nameEnd: number;
	attributes: Map<string, Attribute>;
	words: Words;
	neighbours: Span[];
	repeated: boolean;
	loose: boolean;
};

export type Code = { parts: Part[]; literals: Piece[]; classAttribute: 'class' | 'className'; attribute: (name: string, value: string) => string };
export type Reader = (code: string) => Promise<Code>;
export type Language = 'svelte' | 'html' | 'jsx' | 'vue';

const ENTITIES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;', '{': '&#123;', '}': '&#125;' };

export const plainText = (text: string): string => text.replace(/[&<>]/g, (letter) => ENTITIES[letter]);
export const templateText = (text: string): string => text.replace(/[&<>{}]/g, (letter) => ENTITIES[letter]);
export const plainValue = (text: string): string => text.replace(/[&<>"']/g, (letter) => ENTITIES[letter]);
export const templateValue = (text: string): string => text.replace(/[&<>"'{}]/g, (letter) => ENTITIES[letter]);

export function stringIn(quote: string): (text: string) => string {
	return (text) => {
		const inside = JSON.stringify(text).slice(1, -1);
		if (quote === '"') return `"${inside}"`;
		const bare = inside.replaceAll('\\"', '"');
		return quote === '`' ? `\`${bare.replaceAll('`', '\\`').replaceAll('${', '\\${')}\`` : `'${bare.replaceAll("'", "\\'")}'`;
	};
}

export const shown = (text: string): string => text.replace(/\s+/g, ' ').trim();
export const isPiece = (words: Words | undefined): words is Piece => typeof words === 'object' && words !== null && 'write' in words;

export function trimmed(span: Span, raw: string, text: string, write: (text: string) => string): Piece {
	const lead = raw.length - raw.trimStart().length;
	const tail = raw.length - raw.trimEnd().length;
	return { start: span.start + lead, end: span.end - tail, text: text.trim(), write };
}

export type Child = { kind: 'text'; piece: Piece } | { kind: 'code'; from: string | null; piece: Piece | null } | { kind: 'other' };

export function wordsOf(children: Child[]): Words {
	const said = children.filter((child) => child.kind !== 'other');
	if (said.length === 0) return null;
	const [only] = said;
	if (said.length > 1) return said.some((child) => child.kind === 'code') ? 'data' : null;
	if (only.kind === 'text') return only.piece;
	return only.piece ?? (only.from ? { from: only.from } : 'data');
}
