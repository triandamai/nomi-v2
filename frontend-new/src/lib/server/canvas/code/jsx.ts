import { type Attribute, type Child, type Code, type Part, plainValue, templateText, trimmed, wordsOf } from './part';
import { childrenOf, classStringsIn, isNode, isString, nameOf, type Node, nodesIn, parseScript, stringsIn } from './script';

const ELEMENTS = new Set(['JSXElement', 'JSXFragment']);

function tagOf(name: Node): string {
	if (name.type === 'JSXMemberExpression') return `${tagOf(name.object as Node)}.${tagOf(name.property as Node)}`;
	return String(name.name);
}

function attributeOf(node: Node, code: string): Attribute {
	const span = { start: node.start, end: node.end };
	const value = isNode(node.value) ? node.value : null;
	if (!value) return { ...span, pieces: [], fixed: true, from: null };
	if (isString(value)) {
		return { ...span, pieces: [{ start: value.start + 1, end: value.end - 1, text: value.value, write: plainValue }], fixed: true, from: null };
	}
	const expression = isNode(value.expression) ? value.expression : null;
	if (!expression) return { ...span, pieces: [], fixed: false, from: null };
	return { ...span, pieces: classStringsIn(expression, code), fixed: isString(expression), from: nameOf(expression) };
}

function childOf(node: Node, code: string): Child {
	if (node.type === 'JSXText') {
		const raw = code.slice(node.start, node.end);
		return raw.trim() ? { kind: 'text', piece: trimmed(node, raw, String(node.value), templateText) } : { kind: 'other' };
	}
	const expression = node.type === 'JSXExpressionContainer' && isNode(node.expression) ? node.expression : null;
	if (!expression || expression.type === 'JSXEmptyExpression') return { kind: 'other' };
	const rendersParts = childrenOf(expression).some(function hasPart(inner): boolean {
		return ELEMENTS.has(inner.type) || childrenOf(inner).some(hasPart);
	});
	return rendersParts ? { kind: 'other' } : { kind: 'code', from: nameOf(expression), piece: isString(expression) ? stringsIn(expression, code)[0] : null };
}

export async function readJsx(code: string): Promise<Code> {
	const program = parseScript(code);
	const parts: Part[] = [];

	const walk = (node: Node, parent: Node | null, repeated: boolean): void => {
		if (node.type === 'JSXElement') {
			const opening = node.openingElement as Node;
			const siblings = parent && ELEMENTS.has(parent.type) ? nodesIn(parent.children).filter((child) => ELEMENTS.has(child.type) || (child.type === 'JSXExpressionContainer' && (child.expression as Node).type !== 'JSXEmptyExpression')) : [];
			parts.push({
				start: node.start,
				end: node.end,
				tag: tagOf(opening.name as Node),
				nameEnd: (opening.name as Node).end,
				attributes: new Map(
					nodesIn(opening.attributes)
						.filter((one) => one.type === 'JSXAttribute')
						.map((one) => [tagOf(one.name as Node), attributeOf(one, code)]),
				),
				words: wordsOf(nodesIn(node.children).map((child) => childOf(child, code))),
				neighbours: siblings.map(({ start, end }) => ({ start, end })),
				repeated,
				loose: siblings.length > 0,
			});
		}
		const isMap = node.type === 'CallExpression' && isNode(node.callee) && isNode(node.callee.property) && node.callee.property.name === 'map';
		for (const child of childrenOf(node)) walk(child, node, ELEMENTS.has(node.type) ? false : repeated || isMap);
	};
	walk(program, null, false);
	return { parts, literals: stringsIn(program, code), classAttribute: 'className', attribute: (name, value) => `${name}="${plainValue(value)}"` };
}
