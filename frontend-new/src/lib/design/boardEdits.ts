import { childrenOf, componentUsedBy, expandPenComponents, indexComponents, isObject, type PenLayoutNode } from './penLayout';

export type BoardEdit = { screen: string; part: string; text?: string; fill?: string };
export type BoardPart = {
	id: string;
	screen: string;
	part: string;
	kind: 'text' | 'icon' | 'shape' | 'other';
	text: string | null;
	fill: string | null;
	outer: string | null;
};
type Board = { children?: unknown; variables?: unknown };
type Components = Map<string, PenLayoutNode>;

const SHAPES = new Set(['frame', 'group', 'rectangle', 'ellipse', 'component']);
const DESIGN_OF = /^d\d+-/;

function readBoard(json: string): Board | null {
	try {
		const board: unknown = JSON.parse(json);
		return isObject(board) ? board : null;
	} catch {
		return null;
	}
}

function find(node: PenLayoutNode, id: string): PenLayoutNode | null {
	if (node.id === id) return node;
	for (const child of childrenOf(node)) {
		const found = find(child, id);
		if (found) return found;
	}
	return null;
}

function change(node: PenLayoutNode, inside: string[], props: Record<string, string>, components: Components): boolean {
	const [id, ...deeper] = inside;
	if (id === undefined) {
		Object.assign(node, props);
		return true;
	}
	const component = components.get(componentUsedBy(node) ?? '');
	const original = component && find(component, id);
	if (!original) return false;
	const changes = isObject(node.descendants) ? node.descendants : {};
	const own = isObject(changes[id]) ? changes[id] : {};
	if (deeper.length === 0) {
		node.descendants = { ...changes, [id]: { ...own, ...props } };
		return true;
	}
	const copy: PenLayoutNode = { ...original, ...own };
	if (!change(copy, deeper, props, components)) return false;
	node.descendants = { ...changes, [id]: { ...own, descendants: copy.descendants } };
	return true;
}

export function applyBoardEdits(json: string, edits: BoardEdit[]): { json: string; gone: string[] } {
	if (edits.length === 0) return { json, gone: [] };
	const board = readBoard(json);
	const screens = board ? childrenOf(board as PenLayoutNode) : [];
	const components: Components = new Map();
	indexComponents(structuredClone(screens), components);
	const gone: string[] = [];
	for (const { screen, part, text, fill } of edits) {
		const [first, ...inside] = part.split('/');
		const on = screens.find((one) => one.id === screen);
		const node = on && find(on, first);
		const props = { ...(text !== undefined && { content: text }), ...(fill !== undefined && { fill }) };
		if (!node || !change(node, inside, props, components)) gone.push(part);
	}
	return { json: board ? JSON.stringify(board) : json, gone };
}

function soleColour(fill: unknown): string | null {
	const [only, ...more] = Array.isArray(fill) ? fill : [fill];
	if (more.length > 0) return null;
	const colour = isObject(only) ? only.color : only;
	return typeof colour === 'string' ? colour : null;
}

const hasPicture = (fill: unknown): boolean => (Array.isArray(fill) ? fill : [fill]).some((one) => isObject(one) && one.type === 'image');

function kindOf(node: PenLayoutNode): BoardPart['kind'] {
	const type = (typeof node.type === 'string' ? node.type : 'frame').toLowerCase();
	if (type === 'text') return 'text';
	if (type === 'icon' || type === 'icon_font') return 'icon';
	return SHAPES.has(type) && !hasPicture(node.fill) ? 'shape' : 'other';
}

export function readBoardParts(json: string): Map<string, BoardPart> {
	const parts = new Map<string, BoardPart>();
	const board = readBoard(json);
	if (!board) return parts;
	const screens = childrenOf(board as PenLayoutNode);
	const add = (node: PenLayoutNode, screen: string, outer: string | null) => {
		const id = node.id as string;
		const kind = kindOf(node);
		const words = node.content ?? node.text;
		parts.set(id, { id, screen, part: id.replace(/~\d+/g, ''), kind, text: kind === 'text' && typeof words === 'string' ? words : null, fill: soleColour(node.fill), outer });
		for (const child of childrenOf(node)) add(child, screen, id);
	};
	expandPenComponents(board).children.forEach((node, index) => add(node, String(screens[index].id ?? node.id), null));
	return parts;
}

export function boardColours(json: string, screen: string): string[] {
	const board = readBoard(json);
	const drawn = board && childrenOf(board as PenLayoutNode).find((one) => one.id === screen);
	if (!drawn || !isObject(board.variables)) return [];
	const used = new Set([...JSON.stringify(drawn).matchAll(/"\$(d\d+-)/g)].map(([, design]) => design));
	return Object.entries(board.variables).flatMap(([name, value]) => {
		const design = DESIGN_OF.exec(name)?.[0];
		const isColour = isObject(value) ? value.type === 'color' : typeof value === 'string' && value.startsWith('#');
		return isColour && (!design || used.has(design)) ? [name] : [];
	});
}
