import type { FlowInspectElement } from './types';

export interface RedlineSegment {
	id: string;
	x1: number;
	y1: number;
	x2: number;
	y2: number;
	label: string;
	midX: number;
	midY: number;
	axis: 'x' | 'y';
}

export function hitTestInspectElement(
	elements: FlowInspectElement[],
	localX: number,
	localY: number,
): FlowInspectElement | null {
	let best: FlowInspectElement | null = null;
	let bestArea = Infinity;
	for (const el of elements) {
		if (localX < el.x || localX > el.x + el.w || localY < el.y || localY > el.y + el.h) continue;
		const area = el.w * el.h;
		if (area < bestArea) {
			bestArea = area;
			best = el;
		}
	}
	return best;
}

function makeSeg(id: string, x1: number, y1: number, x2: number, y2: number, axis: 'x' | 'y'): RedlineSegment | null {
	const dist = Math.round(axis === 'x' ? Math.abs(x2 - x1) : Math.abs(y2 - y1));
	if (dist < 1) return null;
	return {
		id,
		x1,
		y1,
		x2,
		y2,
		label: `${dist}px`,
		midX: (x1 + x2) / 2,
		midY: (y1 + y2) / 2,
		axis,
	};
}

export function computeRedlines(
	selected: FlowInspectElement,
	target: FlowInspectElement | null,
	frameW: number,
	frameH: number,
): RedlineSegment[] {
	const out: RedlineSegment[] = [];
	const push = (seg: RedlineSegment | null) => {
		if (seg) out.push(seg);
	};

	const selCx = selected.x + selected.w / 2;
	const selCy = selected.y + selected.h / 2;

	if (!target || target.id === selected.id) {
		push(makeSeg('edge-top', selCx, 0, selCx, selected.y, 'y'));
		push(makeSeg('edge-bottom', selCx, selected.y + selected.h, selCx, frameH, 'y'));
		push(makeSeg('edge-left', 0, selCy, selected.x, selCy, 'x'));
		push(makeSeg('edge-right', selected.x + selected.w, selCy, frameW, selCy, 'x'));
		return out;
	}

	const selRight = selected.x + selected.w;
	const selBottom = selected.y + selected.h;
	const tgtRight = target.x + target.w;
	const tgtBottom = target.y + target.h;

	const selectedInsideTarget =
		selected.x >= target.x && selRight <= tgtRight && selected.y >= target.y && selBottom <= tgtBottom;
	const targetInsideSelected =
		target.x >= selected.x && tgtRight <= selRight && target.y >= selected.y && tgtBottom <= selBottom;

	if (selectedInsideTarget || targetInsideSelected) {
		const inner = selectedInsideTarget ? selected : target;
		const outer = selectedInsideTarget ? target : selected;
		const cx = inner.x + inner.w / 2;
		const cy = inner.y + inner.h / 2;
		push(makeSeg('in-top', cx, outer.y, cx, inner.y, 'y'));
		push(makeSeg('in-bottom', cx, inner.y + inner.h, cx, outer.y + outer.h, 'y'));
		push(makeSeg('in-left', outer.x, cy, inner.x, cy, 'x'));
		push(makeSeg('in-right', inner.x + inner.w, cy, outer.x + outer.w, cy, 'x'));
		return out;
	}

	if (selRight < target.x) {
		push(makeSeg('gap-right', selRight, selCy, target.x, selCy, 'x'));
	} else if (tgtRight < selected.x) {
		push(makeSeg('gap-left', tgtRight, selCy, selected.x, selCy, 'x'));
	}

	if (selBottom < target.y) {
		push(makeSeg('gap-bottom', selCx, selBottom, selCx, target.y, 'y'));
	} else if (tgtBottom < selected.y) {
		push(makeSeg('gap-top', selCx, tgtBottom, selCx, selected.y, 'y'));
	}

	return out;
}

export function buildCssSnippet(el: FlowInspectElement): string {
	const lines: string[] = [`width: ${el.w}px;`, `height: ${el.h}px;`];
	if (el.styles.padding && el.styles.padding !== '0px') lines.push(`padding: ${el.styles.padding};`);
	if (el.styles.gap && el.styles.gap !== 'normal' && el.styles.gap !== '0px') lines.push(`gap: ${el.styles.gap};`);
	if (el.styles.radius && el.styles.radius !== '0px') lines.push(`border-radius: ${el.styles.radius};`);
	if (el.styles.bgToken) lines.push(`background: var(${el.styles.bgToken});`);
	else if (el.styles.bg) lines.push(`background: ${el.styles.bg};`);
	if (el.styles.colorToken) lines.push(`color: var(${el.styles.colorToken});`);
	else if (el.styles.color) lines.push(`color: ${el.styles.color};`);
	if (el.styles.borderToken) lines.push(`border: 1px solid var(${el.styles.borderToken});`);
	if (el.styles.font) lines.push(`font-family: ${el.styles.font};`);
	if (el.styles.size) lines.push(`font-size: ${el.styles.size};`);
	if (el.styles.weight && el.styles.weight !== '400') lines.push(`font-weight: ${el.styles.weight};`);
	if (el.styles.lineHeight) lines.push(`line-height: ${el.styles.lineHeight};`);
	return lines.join('\n');
}

export function buildSvelteSnippet(el: FlowInspectElement): string {
	const name = el.component ?? el.tag;
	const attrs = Object.entries(el.props ?? {})
		.filter(([, v]) => v !== '')
		.map(([k, v]) => `${k}="${v}"`)
		.join(' ');
	const open = attrs ? `<${name} ${attrs}>` : `<${name}>`;
	if (name === 'Input' || name === 'Textarea' || name === 'Switch' || name === 'OtpInput' || name === 'Mascot') {
		return attrs ? `<${name} ${attrs} />` : `<${name} />`;
	}
	const inner = el.label.replace(/\s+/g, ' ').trim();
	if (!inner) return attrs ? `<${name} ${attrs} />` : `<${name} />`;
	return `${open}${inner}</${name}>`;
}
