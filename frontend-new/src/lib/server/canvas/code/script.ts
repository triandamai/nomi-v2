import { parse, type ParserPlugin } from '@babel/parser';
import { stringIn, type Piece } from './part';

export type Node = { type: string; start: number; end: number; [key: string]: unknown };

export const isNode = (value: unknown): value is Node => typeof value === 'object' && value !== null && typeof (value as Node).type === 'string';

export function nodesIn(value: unknown): Node[] {
	if (Array.isArray(value)) return value.filter(isNode);
	return isNode(value) ? [value] : [];
}

const BESIDE_THE_CODE = new Set(['loc', 'metadata', 'leadingComments', 'trailingComments', 'innerComments', 'extra', 'tokens', 'errors', 'comments']);

export function childrenOf(node: Node): Node[] {
	return Object.entries(node).flatMap(([name, value]) => (BESIDE_THE_CODE.has(name) ? [] : nodesIn(value)));
}

export const isString = (node: Node): node is Node & { value: string } => (node.type === 'StringLiteral' || node.type === 'Literal') && typeof node.value === 'string';

const NOT_SHOWN: Record<string, string[]> = {
	ImportDeclaration: ['source'],
	ExportNamedDeclaration: ['source'],
	ExportAllDeclaration: ['source'],
	JSXAttribute: ['value'],
	TSLiteralType: ['literal'],
	ImportExpression: ['source'],
};

export function stringsIn(root: Node, code: string, offset = 0): Piece[] {
	const found: Piece[] = [];
	const walk = (node: Node): void => {
		if (isString(node)) {
			const start = node.start + offset;
			const end = node.end + offset;
			found.push({ start, end, text: node.value, write: stringIn(code[start]) });
			return;
		}
		for (const [name, value] of Object.entries(node)) {
			if (BESIDE_THE_CODE.has(name) || NOT_SHOWN[node.type]?.includes(name)) continue;
			if (name === 'key' && node.computed !== true) continue;
			nodesIn(value).forEach(walk);
		}
	};
	walk(root);
	return found;
}

export function parseScript(code: string, typed = true): Node {
	const plugins: ParserPlugin[] = typed ? ['typescript', 'jsx'] : ['jsx'];
	return parse(code, { sourceType: 'module', plugins }).program as unknown as Node;
}

export function stringsInScript(script: string, code: string, offset: number): Piece[] {
	try {
		const program = parse(script, { sourceType: 'module', plugins: ['typescript'] }).program as unknown as Node;
		return stringsIn(program, code, offset);
	} catch {
		return [];
	}
}

export function nameOf(node: Node | null): string | null {
	if (!node) return null;
	if (node.type === 'Identifier') return String(node.name);
	const object = node.object;
	const property = node.property;
	const fromProps = node.type === 'MemberExpression' && isNode(object) && object.type === 'Identifier' && object.name === 'props' && node.computed !== true;
	return fromProps && isNode(property) && property.type === 'Identifier' ? String(property.name) : null;
}

export function classStringsIn(expression: Node, code: string): Piece[] {
	if (isString(expression)) return [inside(expression, expression.value, code)];
	if (expression.type === 'TemplateLiteral') {
		return nodesIn(expression.quasis).map((quasi) => ({ start: quasi.start, end: quasi.end, text: code.slice(quasi.start, quasi.end), write: (text) => text }));
	}
	const listed = expression.type === 'CallExpression' ? nodesIn(expression.arguments) : expression.type === 'ArrayExpression' ? nodesIn(expression.elements) : [];
	return listed.filter((one) => isString(one) || one.type === 'TemplateLiteral').flatMap((one) => classStringsIn(one, code));
}

function inside(node: Node, text: string, code: string): Piece {
	const quote = code[node.start];
	return { start: node.start + 1, end: node.end - 1, text, write: (value) => stringIn(quote)(value).slice(1, -1) };
}
