import { type Attribute, type Child, type Code, type Part, plainText, plainValue, trimmed, wordsOf } from './part';

type Place = { startOffset: number; endOffset: number };
type Location = Place & { startTag?: Place & { attrs?: Record<string, Place> }; attrs?: Record<string, Place> };
export type Node = { nodeName: string; tagName?: string; value?: string; attrs?: { name: string; value: string }[]; childNodes?: Node[]; sourceCodeLocation?: Location | null };

const isElement = (node: Node): boolean => node.tagName !== undefined;

function attributeOf(place: Place, value: string, code: string): Attribute {
	const span = { start: place.startOffset, end: place.endOffset };
	const raw = code.slice(span.start, span.end);
	const equals = raw.indexOf('=');
	if (equals < 0) return { ...span, pieces: [], fixed: true, from: null };
	const said = raw.slice(equals + 1).trimStart();
	const quoted = said[0] === '"' || said[0] === "'";
	const start = span.end - said.length + (quoted ? 1 : 0);
	const piece = { start, end: span.end - (quoted ? 1 : 0), text: value, write: (text: string) => (quoted ? plainValue(text) : `"${plainValue(text)}"`) };
	return { ...span, pieces: [piece], fixed: true, from: null };
}

function childOf(node: Node, code: string): Child {
	const place = node.sourceCodeLocation;
	if (node.nodeName !== '#text' || !place || !node.value?.trim()) return { kind: 'other' };
	const span = { start: place.startOffset, end: place.endOffset };
	return { kind: 'text', piece: trimmed(span, code.slice(span.start, span.end), node.value, plainText) };
}

export async function treeOf(code: string): Promise<Node> {
	const { parse } = await import('parse5');
	return parse(code, { sourceCodeLocationInfo: true }) as unknown as Node;
}

export async function readHtml(code: string): Promise<Code> {
	const parts: Part[] = [];
	const walk = (node: Node): void => {
		const children = node.childNodes ?? [];
		const neighbours = children.flatMap((child) => (isElement(child) && child.sourceCodeLocation ? [{ start: child.sourceCodeLocation.startOffset, end: child.sourceCodeLocation.endOffset }] : []));
		for (const child of children) {
			const place = child.sourceCodeLocation;
			if (isElement(child) && place) {
				const attributes = place.startTag?.attrs ?? place.attrs ?? {};
				parts.push({
					start: place.startOffset,
					end: place.endOffset,
					tag: child.tagName as string,
					nameEnd: place.startOffset + 1 + (child.tagName as string).length,
					attributes: new Map((child.attrs ?? []).flatMap(({ name, value }) => (attributes[name] ? [[name, attributeOf(attributes[name], value, code)] as const] : []))),
					words: wordsOf((child.childNodes ?? []).map((one) => childOf(one, code))),
					neighbours,
					repeated: false,
					loose: !/^(html|head|body)$/.test(child.tagName as string),
				});
			}
			walk(child);
		}
	};
	walk(await treeOf(code));
	return { parts, literals: [], classAttribute: 'class', attribute: (name, value) => `${name}="${plainValue(value)}"` };
}

export async function startOfNode(code: string, steps: number[]): Promise<number | null> {
	const page = (await treeOf(code)).childNodes?.find((node) => node.tagName === 'html');
	const body = page?.childNodes?.find((node) => node.tagName === 'body');
	const node = steps.reduce<Node | undefined>((parent, step) => parent?.childNodes?.filter(isElement)[step], body);
	return node?.sourceCodeLocation?.startOffset ?? null;
}
