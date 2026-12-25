import { type Attribute, type Child, type Code, type Part, type Span, templateText, templateValue, trimmed, wordsOf } from './part';
import { childrenOf, classStringsIn, isNode, isString, nameOf, type Node, nodesIn, stringsIn } from './script';

const ELEMENTS = new Set(['RegularElement', 'Component', 'SvelteElement', 'SvelteComponent', 'SvelteSelf', 'SlotElement', 'TitleElement', 'SvelteFragment']);
const PLACED = new Set([...ELEMENTS, 'IfBlock', 'EachBlock', 'AwaitBlock', 'KeyBlock']);

const expressionOf = (node: Node): Node | null => (isNode(node.expression) ? node.expression : null);

function attributeOf(node: Node, code: string): Attribute {
	const span = { start: node.start, end: node.end };
	const values = nodesIn(node.value);
	const texts = values.filter((value) => value.type === 'Text');
	const expression = values.length === 1 && values[0].type === 'ExpressionTag' ? expressionOf(values[0]) : null;
	if (expression) return { ...span, pieces: classStringsIn(expression, code), fixed: isString(expression), from: nameOf(expression) };
	const pieces = texts.map((text) => ({ start: text.start, end: text.end, text: String(text.data), write: templateValue }));
	return { ...span, pieces, fixed: values.length === texts.length, from: null };
}

function childOf(node: Node, code: string): Child {
	if (node.type === 'Text') {
		const raw = String(node.raw);
		return raw.trim() ? { kind: 'text', piece: trimmed(node, raw, String(node.data), templateText) } : { kind: 'other' };
	}
	const expression = expressionOf(node);
	if (node.type === 'ExpressionTag' && expression) {
		return { kind: 'code', from: nameOf(expression), piece: isString(expression) ? stringsIn(expression, code)[0] : null };
	}
	const callee = node.type === 'RenderTag' && expression ? (isNode(expression.expression) ? expression.expression : expression).callee : null;
	if (isNode(callee) && nameOf(callee) === 'children') return { kind: 'code', from: 'children', piece: null };
	return node.type === 'SlotElement' ? { kind: 'code', from: 'children', piece: null } : { kind: 'other' };
}

export async function readSvelte(code: string): Promise<Code> {
	const { parse } = await import('svelte/compiler');
	const root = parse(code, { modern: true }) as unknown as { fragment: Node; instance: { content: Node } | null; module: { content: Node } | null };
	const parts: Part[] = [];
	const literals = [root.instance, root.module].flatMap((script) => (script ? stringsIn(script.content, code) : []));

	const walk = (fragment: Node, repeated: boolean): void => {
		const nodes = nodesIn(fragment.nodes);
		const neighbours: Span[] = nodes.filter((node) => PLACED.has(node.type)).map(({ start, end }) => ({ start, end }));
		for (const node of nodes) {
			if (node.type === 'EachBlock' && isNode(node.expression)) literals.push(...stringsIn(node.expression, code));
			const inner = isNode(node.fragment) ? node.fragment : null;
			if (ELEMENTS.has(node.type)) {
				const tag = String(node.name);
				parts.push({
					start: node.start,
					end: node.end,
					tag,
					nameEnd: node.start + 1 + tag.length,
					attributes: new Map(
						nodesIn(node.attributes)
							.filter((one) => one.type === 'Attribute')
							.map((one) => [String(one.name), attributeOf(one, code)]),
					),
					words: wordsOf(nodesIn(inner?.nodes).map((child) => childOf(child, code))),
					neighbours,
					repeated,
					loose: true,
				});
			}
			for (const child of childrenOf(node)) if (child.type === 'Fragment') walk(child, node.type === 'EachBlock');
		}
	};
	walk(root.fragment, false);
	return { parts, literals, classAttribute: 'class', attribute: (name, value) => `${name}="${templateValue(value)}"` };
}

