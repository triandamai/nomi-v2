export interface PenLayoutNode {
	id?: string;
	type?: string;
	children?: PenLayoutNode[];
	[key: string]: unknown;
}

export interface ExpandedPen {
	children: PenLayoutNode[];
	variables?: unknown;
	componentOf: Map<string, string>;
}

export type TextAlign = 'left' | 'center' | 'right';

export interface LaidOutText {
	lines: string[];
	fontSize: number;
	lineHeight: number;
	align: TextAlign;
}

export interface LaidOutBox {
	x: number;
	y: number;
	width: number;
	height: number;
	text?: LaidOutText;
}

export type MeasureText = (node: PenLayoutNode, text: string) => number;

const DEEPEST_COMPONENT = 12;
const MOST_LINES = 200;
const ICON_SIZE = 20;
export const DEFAULT_FONT_SIZE = 16;
export const SMALLEST_FONT_SIZE = 6;
export const DEFAULT_LINE_HEIGHT = 1.35;
const DEFAULT_SHAPE_SIZE = 24;
const UNBOUNDED_FILL_SIZE = 100;

export function isObject(value: unknown): value is Record<string, unknown> {
	return value !== null && typeof value === 'object' && !Array.isArray(value);
}

export function childrenOf(node: PenLayoutNode): PenLayoutNode[] {
	return Array.isArray(node.children) ? node.children.filter(isObject) : [];
}

export function componentUsedBy(node: PenLayoutNode): string | null {
	const type = typeof node.type === 'string' ? node.type.trim().toLowerCase() : '';
	const used = node.ref ?? node.componentId;
	if (type !== 'ref' && type !== 'instance' && (type || !used)) return null;
	return typeof used === 'string' ? used : '';
}

function isComponent(node: PenLayoutNode): boolean {
	return node.reusable === true || node.isComponent === true || node.type === 'component';
}

export function indexComponents(nodes: PenLayoutNode[], found: Map<string, PenLayoutNode>): void {
	for (const node of nodes) {
		if (isComponent(node) && typeof node.id === 'string') found.set(node.id, node);
		indexComponents(childrenOf(node), found);
	}
}

function withDescendantChanges(node: PenLayoutNode, changes: Record<string, unknown>): PenLayoutNode {
	const own = typeof node.id === 'string' ? changes[node.id] : undefined;
	const changed: PenLayoutNode = isObject(own) ? { ...node, ...own } : { ...node };
	if (Array.isArray(changed.children)) changed.children = childrenOf(changed).map((child) => withDescendantChanges(child, changes));
	return changed;
}

function mergeUse(component: PenLayoutNode, use: PenLayoutNode): PenLayoutNode {
	const { type: _type, ref: _ref, componentId: _componentId, descendants, reusable: _useReusable, ...own } = use;
	const { reusable: _reusable, isComponent: _isComponent, ...template } = component;
	const merged: PenLayoutNode = { ...template, type: template.type === 'component' ? 'frame' : template.type, ...own };
	return isObject(descendants) ? withDescendantChanges(merged, descendants) : merged;
}

export function expandPenComponents(doc: { children?: unknown; variables?: unknown }): ExpandedPen {
	const top = childrenOf(doc as PenLayoutNode);
	const components = new Map<string, PenLayoutNode>();
	indexComponents(top, components);
	const componentOf = new Map<string, string>();
	const taken = new Set<string>();

	function claimId(wanted: string): string {
		let id = wanted;
		for (let n = 2; taken.has(id); n++) id = `${wanted}~${n}`;
		taken.add(id);
		return id;
	}

	function expand(node: PenLayoutNode, scope: string, depth: number): PenLayoutNode {
		let whole = node;
		let origin: string | null = null;
		let level = depth;
		for (let used = componentUsedBy(whole); used !== null; used = componentUsedBy(whole)) {
			const component = level < DEEPEST_COMPONENT ? components.get(used) : undefined;
			if (!component) {
				whole = { ...whole, type: 'frame' };
				break;
			}
			origin ??= used;
			whole = mergeUse(component, whole);
			level++;
		}
		const id = claimId(`${scope}${node.id || origin || node.type || 'node'}`);
		if (origin !== null) componentOf.set(id, origin);
		const partScope = origin === null ? scope : `${id}/`;
		const parts = Array.isArray(whole.children) ? { children: childrenOf(whole).map((child) => expand(child, partScope, level + 1)) } : {};
		return { ...whole, id, ...parts };
	}

	return { ...doc, children: top.map((node) => expand(node, '', 0)), componentOf };
}

type Size = { kind: 'fixed'; value: number } | { kind: 'fill' | 'fit'; fallback: number | null };
type Sides = { top: number; right: number; bottom: number; left: number };

export function penNumber(raw: unknown, variables: Record<string, unknown>, theme: string): number | null {
	const value = typeof raw === 'string' && raw.trim().startsWith('$') ? variableValue(raw.trim(), variables, theme) : raw;
	const parsed = typeof value === 'string' && value.trim() ? Number(value) : value;
	return typeof parsed === 'number' && Number.isFinite(parsed) ? parsed : null;
}

function variableValue(token: string, variables: Record<string, unknown>, theme: string): unknown {
	const key = token.replace(/^\$(?:--)?/, '');
	const entry = variables[key] ?? variables[`--${key}`];
	const value = isObject(entry) && 'value' in entry ? entry.value : entry;
	if (!Array.isArray(value)) return value;
	const themed = value.find((option) => isObject(option) && isObject(option.theme) && Object.values(option.theme).includes(theme));
	const chosen = themed ?? value[0];
	return isObject(chosen) && 'value' in chosen ? chosen.value : chosen;
}

export function layOutPen(
	pen: { children: PenLayoutNode[]; variables?: unknown },
	options: { measure: MeasureText; themeOf?: (screen: PenLayoutNode) => string }
): Map<string, LaidOutBox> {
	const boxes = new Map<string, LaidOutBox>();
	const variables = isObject(pen.variables) ? pen.variables : {};
	let theme = '';

	const number = (raw: unknown) => penNumber(raw, variables, theme);

	function size(raw: unknown): Size {
		const known = number(raw);
		if (known !== null) return { kind: 'fixed', value: Math.max(0, known) };
		const [, kind, fallback] = (typeof raw === 'string' && /^(fill_container|fit_content)(?:\((.*)\))?$/.exec(raw.trim())) || [];
		return { kind: kind === 'fill_container' ? 'fill' : 'fit', fallback: number(fallback) };
	}

	function padding(raw: unknown): Sides {
		const all = number(raw);
		const values = all !== null ? [all] : Array.isArray(raw) ? raw.map((side) => number(side) ?? 0) : [];
		if (values.length === 1) return { top: values[0], right: values[0], bottom: values[0], left: values[0] };
		if (values.length === 2) return { top: values[0], right: values[1], bottom: values[0], left: values[1] };
		if (values.length === 4) return { top: values[0], right: values[1], bottom: values[2], left: values[3] };
		return { top: 0, right: 0, bottom: 0, left: 0 };
	}

	function known(wanted: Size, available: number | null): number | null {
		if (wanted.kind === 'fixed') return wanted.value;
		return wanted.kind === 'fill' ? (available ?? wanted.fallback) : null;
	}

	function place(node: PenLayoutNode, box: Omit<LaidOutBox, 'x' | 'y'>): LaidOutBox {
		const placed = { x: 0, y: 0, ...box };
		boxes.set(node.id as string, placed);
		return placed;
	}

	function shape(node: PenLayoutNode, availableWidth: number | null, availableHeight: number | null, natural: number, unbounded: number): LaidOutBox {
		const side = (wanted: Size, available: number | null) =>
			wanted.kind === 'fixed' ? wanted.value : wanted.kind === 'fill' ? (available ?? wanted.fallback ?? unbounded) : (wanted.fallback ?? natural);
		return place(node, { width: side(size(node.width), availableWidth), height: side(size(node.height), availableHeight) });
	}

	function text(node: PenLayoutNode, availableWidth: number | null, availableHeight: number | null): LaidOutBox {
		const width = size(node.width);
		const height = size(node.height);
		const wrapsToColumn = node.textGrowth === 'fixed-width';
		const fontSize = Math.max(SMALLEST_FONT_SIZE, number(node.fontSize) ?? DEFAULT_FONT_SIZE);
		const rawLineHeight = number(node.lineHeight) ?? DEFAULT_LINE_HEIGHT;
		const lineHeight = rawLineHeight < 5 ? fontSize * rawLineHeight : rawLineHeight;
		const letterSpacing = number(node.letterSpacing) ?? 0;
		const measure = (line: string) => (line ? Math.max(0, options.measure(node, line) + ([...line].length - 1) * letterSpacing) : 0);
		const limit = known(width, availableWidth) ?? (width.kind === 'fit' && wrapsToColumn ? (availableWidth ?? width.fallback) : null);
		const content = String(node.content ?? '');

		let lines = limit === null ? content.replace(/\r?\n$/, '').split(/\r?\n/) : wrapWords(content, limit, measure);
		if (lines.length === 0) lines = [''];
		if (String(node.textOverflow ?? '').trim().toLowerCase() === 'ellipsis') {
			const most = lineLimit(node.maxLines) ?? (height.kind === 'fixed' ? Math.max(1, Math.floor(height.value / Math.max(1, lineHeight))) : wrapsToColumn ? null : 1);
			if (most !== null) lines = cutToLines(lines, most, limit, measure);
		}

		const textWidth = Math.ceil(Math.max(0, ...lines.map(measure)));
		const textHeight = Math.ceil(lines.length * lineHeight);
		const hugged = width.kind === 'fit' ? (width.fallback ?? textWidth) : textWidth;
		const align = node.textAlign === 'center' ? 'center' : node.textAlign === 'right' ? 'right' : 'left';
		return place(node, {
			width: known(width, availableWidth) ?? Math.max(hugged, wrapsToColumn ? (limit ?? 0) : 0),
			height: known(height, availableHeight) ?? Math.max(textHeight, height.kind === 'fit' ? (height.fallback ?? 0) : 0),
			text: { lines, fontSize, lineHeight, align }
		});
	}

	function freeFrame(parts: PenLayoutNode[], pad: Sides, innerWidth: number | null, innerHeight: number | null) {
		let width = 0;
		let height = 0;
		for (const part of parts) {
			const box = layOut(part, innerWidth, innerHeight);
			box.x = number(part.x) ?? 0;
			box.y = number(part.y) ?? 0;
			width = Math.max(width, box.x + box.width);
			height = Math.max(height, box.y + box.height);
		}
		return { width: width + pad.left + pad.right, height: height + pad.top + pad.bottom };
	}

	function frame(node: PenLayoutNode, availableWidth: number | null, availableHeight: number | null): LaidOutBox {
		const wantedWidth = size(node.width);
		const wantedHeight = size(node.height);
		const pad = padding(node.padding);
		const knownWidth = known(wantedWidth, availableWidth);
		const knownHeight = known(wantedHeight, availableHeight);
		const innerWidth = knownWidth === null ? null : Math.max(0, knownWidth - pad.left - pad.right);
		const innerHeight = knownHeight === null ? null : Math.max(0, knownHeight - pad.top - pad.bottom);
		const parts = childrenOf(node).filter((part) => part.enabled !== false);
		const orAtLeast = (wanted: Size, natural: number) => (wanted.kind === 'fit' ? Math.max(wanted.fallback ?? 0, natural) : natural);

		if (node.layout === 'none') {
			const natural = freeFrame(parts, pad, innerWidth, innerHeight);
			return place(node, {
				width: knownWidth ?? orAtLeast(wantedWidth, natural.width),
				height: knownHeight ?? orAtLeast(wantedHeight, natural.height)
			});
		}

		const column = node.layout === 'vertical';
		const main = column ? 'height' : 'width';
		const cross = column ? 'width' : 'height';
		const gap = Math.max(0, number(node.gap) ?? 0);
		const gaps = gap * Math.max(0, parts.length - 1);
		const innerMain = column ? innerHeight : innerWidth;
		const lay = (part: PenLayoutNode, room: number | null) => (column ? layOut(part, innerWidth, room) : layOut(part, room, innerHeight));
		const fills = parts.map((part) => size(part[main]).kind === 'fill');
		const firstPass = parts.map((part, i) => (fills[i] ? null : lay(part, null)));
		const taken = firstPass.reduce((sum, box) => sum + (box?.[main] ?? 0), 0);
		const share = innerMain === null ? null : Math.max(0, (innerMain - taken - gaps) / fills.filter(Boolean).length);
		const laid = parts.map((part, i) => firstPass[i] ?? lay(part, share));

		const filled = laid.reduce((sum, box) => sum + box[main], 0);
		const naturalMain = filled + gaps;
		const naturalCross = Math.max(0, ...laid.map((box) => box[cross]));
		const width = knownWidth ?? orAtLeast(wantedWidth, (column ? naturalCross : naturalMain) + pad.left + pad.right);
		const height = knownHeight ?? orAtLeast(wantedHeight, (column ? naturalMain : naturalCross) + pad.top + pad.bottom);
		const roomWidth = Math.max(0, width - pad.left - pad.right);
		const roomHeight = Math.max(0, height - pad.top - pad.bottom);
		const roomMain = column ? roomHeight : roomWidth;
		const roomCross = column ? roomWidth : roomHeight;

		const justify = String(node.justifyContent ?? 'start').replaceAll('_', '-');
		const spread = justify === 'space-between' && laid.length > 1;
		const step = spread ? Math.max(0, roomMain - filled) / (laid.length - 1) : gap;
		const spare = Math.max(0, roomMain - naturalMain);
		let cursor = justify === 'center' ? spare / 2 : justify === 'end' ? spare : 0;
		for (const box of laid) {
			if (node.alignItems === 'stretch') box[cross] = roomCross;
			const free = roomCross - box[cross];
			const across = node.alignItems === 'center' ? free / 2 : node.alignItems === 'end' ? free : 0;
			box.x = pad.left + (column ? across : cursor);
			box.y = pad.top + (column ? cursor : across);
			cursor += box[main] + step;
		}

		if (!column) {
			const last = laid.at(-1)?.text;
			if (last && last.lines.length <= 1 && (parts.at(-1)?.textAlign ?? 'left') === 'left') {
				if (laid.length > 1 && (spread || justify === 'end')) last.align = 'right';
				else if (laid.length === 1 && justify === 'center') last.align = 'center';
			}
		}
		return place(node, { width, height });
	}

	function layOut(node: PenLayoutNode, availableWidth: number | null, availableHeight: number | null): LaidOutBox {
		if (node.type === 'text' || node.type === 'icon_font') return text(node, availableWidth, availableHeight);
		if (node.type === 'icon') return shape(node, availableWidth, availableHeight, ICON_SIZE, ICON_SIZE);
		if (node.type === 'rectangle' || node.type === 'ellipse' || node.type === 'path') {
			return shape(node, availableWidth, availableHeight, DEFAULT_SHAPE_SIZE, UNBOUNDED_FILL_SIZE);
		}
		return frame(node, availableWidth, availableHeight);
	}

	for (const screen of pen.children) {
		if (screen.enabled === false) continue;
		theme = options.themeOf?.(screen) ?? '';
		const box = layOut(screen, null, null);
		box.x = number(screen.x) ?? 0;
		box.y = number(screen.y) ?? 0;
	}
	return boxes;
}

function lineLimit(raw: unknown): number | null {
	return typeof raw === 'number' && Number.isInteger(raw) && raw >= 0 ? Math.min(MOST_LINES, Math.max(1, raw)) : null;
}

function wrapWords(content: string, width: number, measure: (line: string) => number): string[] {
	const lines: string[] = [];
	for (const paragraph of content.split(/\r?\n/)) {
		if (!paragraph) {
			lines.push('');
			continue;
		}
		let line = '';
		for (const word of paragraph.split(/\s+/).filter(Boolean)) {
			const longer = line ? `${line} ${word}` : word;
			if (line && measure(longer) > width) {
				lines.push(line);
				line = word;
			} else {
				line = longer;
			}
		}
		if (line) lines.push(line);
	}
	return lines;
}

function cutToLines(lines: string[], most: number, width: number | null, measure: (line: string) => number): string[] {
	const kept = lines.slice(0, most);
	const last = kept[kept.length - 1];
	const overflows = lines.length > most || (width !== null && measure(last) > width);
	if (overflows) kept[kept.length - 1] = width === null ? `${last.trimEnd()}…` : withEllipsis(last, width, measure);
	return kept;
}

function withEllipsis(line: string, width: number, measure: (line: string) => number): string {
	const letters = [...line.trimEnd()];
	for (; letters.length > 0; letters.pop()) {
		const cut = `${letters.join('').trimEnd()}…`;
		if (measure(cut) <= width) return cut;
	}
	return '…';
}
