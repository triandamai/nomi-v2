import type { AttributeNode, ElementNode, TemplateChildNode } from '@vue/compiler-dom';
import { type Attribute, type Child, type Code, type Part, plainValue, templateText, trimmed, wordsOf } from './part';
import { stringsInScript } from './script';

const [ELEMENT, TEXT, INTERPOLATION, ATTRIBUTE, DIRECTIVE] = [1, 2, 5, 6, 7];

function attributeOf(node: AttributeNode): Attribute {
	const span = { start: node.loc.start.offset, end: node.loc.end.offset };
	if (!node.value) return { ...span, pieces: [], fixed: true, from: null };
	const quoted = /^["']/.test(node.value.loc.source);
	const piece = {
		start: node.value.loc.start.offset + (quoted ? 1 : 0),
		end: node.value.loc.end.offset - (quoted ? 1 : 0),
		text: node.value.content,
		write: (text: string) => (quoted ? plainValue(text) : `"${plainValue(text)}"`),
	};
	return { ...span, pieces: [piece], fixed: true, from: null };
}

function childOf(node: TemplateChildNode): Child {
	if (node.type === TEXT && 'content' in node) {
		const raw = node.loc.source;
		return raw.trim() ? { kind: 'text', piece: trimmed({ start: node.loc.start.offset, end: node.loc.end.offset }, raw, String(node.content), templateText) } : { kind: 'other' };
	}
	if (node.type === INTERPOLATION) {
		const said = node.loc.source.slice(2, -2).trim();
		return { kind: 'code', from: /^[\w$]+$/.test(said) ? said : null, piece: null };
	}
	return node.type === ELEMENT && (node as ElementNode).tag === 'slot' ? { kind: 'code', from: 'children', piece: null } : { kind: 'other' };
}

export async function readVue(code: string): Promise<Code> {
	const { parse } = await import('@vue/compiler-dom');
	const root = parse(code, { parseMode: 'sfc', onError: (error) => { throw error; } });
	const blocks = root.children.filter((node): node is ElementNode => node.type === ELEMENT);
	const parts: Part[] = [];

	const walk = (children: TemplateChildNode[]): void => {
		const elements = children.filter((node): node is ElementNode => node.type === ELEMENT);
		const neighbours = elements.map(({ loc }) => ({ start: loc.start.offset, end: loc.end.offset }));
		for (const node of elements) {
			const directives = node.props.flatMap((prop) => (prop.type === DIRECTIVE ? [prop.name] : []));
			parts.push({
				start: node.loc.start.offset,
				end: node.loc.end.offset,
				tag: node.tag,
				nameEnd: node.loc.start.offset + 1 + node.tag.length,
				attributes: new Map(node.props.flatMap((prop) => (prop.type === ATTRIBUTE ? [[prop.name, attributeOf(prop as AttributeNode)] as const] : []))),
				words: wordsOf(node.children.map(childOf)),
				neighbours,
				repeated: directives.includes('for'),
				loose: !directives.some((name) => /^(if|else|else-if)$/.test(name)),
			});
			walk(node.children);
		}
	};
	for (const block of blocks) if (block.tag === 'template') walk(block.children);
	const literals = blocks.flatMap((block) => {
		const [script] = block.children;
		return block.tag === 'script' && script ? stringsInScript(script.loc.source, code, script.loc.start.offset) : [];
	});
	return { parts, literals, classAttribute: 'class', attribute: (name, value) => `${name}="${plainValue(value)}"` };
}
