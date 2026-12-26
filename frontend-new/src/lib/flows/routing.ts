import type { FlowEdge, FlowEdgeSide } from './types';

export interface Rect {
	x: number;
	y: number;
	width: number;
	height: number;
}

export interface Point {
	x: number;
	y: number;
}

export interface RoutedEdge {
	edge: FlowEdge;
	points: Point[];
	path: string;
	start: Point;
	end: Point;
	arrowAngle: number;
	labelX: number;
	labelY: number;
	hasHotspot?: boolean;
}

const STUB = 28;
const CORNER_RADIUS = 8;

export function anchorPoint(rect: Rect, side: FlowEdgeSide): Point {
	switch (side) {
		case 'top':
			return { x: rect.x + rect.width / 2, y: rect.y };
		case 'right':
			return { x: rect.x + rect.width, y: rect.y + rect.height / 2 };
		case 'bottom':
			return { x: rect.x + rect.width / 2, y: rect.y + rect.height };
		case 'left':
			return { x: rect.x, y: rect.y + rect.height / 2 };
	}
}

export function inferBestSides(from: Rect, to: Rect): { fromSide: FlowEdgeSide; toSide: FlowEdgeSide } {
	const fromCx = from.x + from.width / 2;
	const fromCy = from.y + from.height / 2;
	const toCx = to.x + to.width / 2;
	const toCy = to.y + to.height / 2;
	const dx = toCx - fromCx;
	const dy = toCy - fromCy;

	if (Math.abs(dx) >= Math.abs(dy)) {
		return dx >= 0 ? { fromSide: 'right', toSide: 'left' } : { fromSide: 'left', toSide: 'right' };
	}
	return dy >= 0 ? { fromSide: 'bottom', toSide: 'top' } : { fromSide: 'top', toSide: 'bottom' };
}

function offsetPoint(p: Point, side: FlowEdgeSide, dist: number): Point {
	switch (side) {
		case 'top':
			return { x: p.x, y: p.y - dist };
		case 'right':
			return { x: p.x + dist, y: p.y };
		case 'bottom':
			return { x: p.x, y: p.y + dist };
		case 'left':
			return { x: p.x - dist, y: p.y };
	}
}

function dedupePoints(raw: Point[]): Point[] {
	const out: Point[] = [];
	for (const pt of raw) {
		const prev = out[out.length - 1];
		if (!prev || Math.hypot(pt.x - prev.x, pt.y - prev.y) > 0.5) {
			out.push(pt);
		}
	}
	const simplified: Point[] = [];
	for (let i = 0; i < out.length; i++) {
		const a = simplified[simplified.length - 1];
		const b = out[i];
		const c = out[i + 1];
		if (a && c) {
			const sameX = Math.abs(a.x - b.x) < 0.5 && Math.abs(b.x - c.x) < 0.5;
			const sameY = Math.abs(a.y - b.y) < 0.5 && Math.abs(b.y - c.y) < 0.5;
			if (sameX || sameY) continue;
		}
		simplified.push(b);
	}
	return simplified;
}

export function buildRoundedPolylinePath(points: Point[], radius = CORNER_RADIUS): string {
	if (points.length === 0) return '';
	if (points.length === 1) return `M ${points[0].x} ${points[0].y}`;
	if (points.length === 2) return `M ${points[0].x} ${points[0].y} L ${points[1].x} ${points[1].y}`;

	const parts: string[] = [`M ${Math.round(points[0].x * 10) / 10} ${Math.round(points[0].y * 10) / 10}`];
	for (let i = 1; i < points.length - 1; i++) {
		const prev = points[i - 1];
		const curr = points[i];
		const next = points[i + 1];
		const v1x = prev.x - curr.x;
		const v1y = prev.y - curr.y;
		const v2x = next.x - curr.x;
		const v2y = next.y - curr.y;
		const len1 = Math.hypot(v1x, v1y);
		const len2 = Math.hypot(v2x, v2y);
		const r = Math.min(radius, len1 / 2, len2 / 2);
		if (r < 0.5) {
			parts.push(`L ${curr.x} ${curr.y}`);
			continue;
		}
		const p1x = curr.x + (v1x / len1) * r;
		const p1y = curr.y + (v1y / len1) * r;
		const p2x = curr.x + (v2x / len2) * r;
		const p2y = curr.y + (v2y / len2) * r;
		parts.push(
			`L ${Math.round(p1x * 10) / 10} ${Math.round(p1y * 10) / 10}`,
			`Q ${Math.round(curr.x * 10) / 10} ${Math.round(curr.y * 10) / 10} ${Math.round(p2x * 10) / 10} ${Math.round(p2y * 10) / 10}`,
		);
	}
	const last = points[points.length - 1];
	parts.push(`L ${Math.round(last.x * 10) / 10} ${Math.round(last.y * 10) / 10}`);
	return parts.join(' ');
}

function longestSegmentMidpoint(points: Point[]): Point {
	if (points.length < 2) return points[0] ?? { x: 0, y: 0 };
	let bestLen = -1;
	let bestMid = { x: (points[0].x + points[1].x) / 2, y: (points[0].y + points[1].y) / 2 };
	for (let i = 0; i < points.length - 1; i++) {
		const a = points[i];
		const b = points[i + 1];
		const len = Math.hypot(b.x - a.x, b.y - a.y);
		if (len > bestLen) {
			bestLen = len;
			bestMid = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
		}
	}
	return bestMid;
}

function hotspotExitPoint(rect: Rect, hotspot: Point, side: FlowEdgeSide): Point {
	switch (side) {
		case 'top':
			return { x: hotspot.x, y: rect.y };
		case 'right':
			return { x: rect.x + rect.width, y: hotspot.y };
		case 'bottom':
			return { x: hotspot.x, y: rect.y + rect.height };
		case 'left':
			return { x: rect.x, y: hotspot.y };
	}
}

export function routeFlowEdge(edge: FlowEdge, fromRect: Rect, toRect: Rect): RoutedEdge {
	const hs = edge.fromHotspot;
	const hasHotspot = Boolean(
		hs &&
			typeof hs.rx === 'number' &&
			Number.isFinite(hs.rx) &&
			hs.rx >= 0 &&
			hs.rx <= 1 &&
			typeof hs.ry === 'number' &&
			Number.isFinite(hs.ry) &&
			hs.ry >= 0 &&
			hs.ry <= 1,
	);
	const start = hasHotspot
		? {
				x: Math.round(fromRect.x + hs!.rx * fromRect.width),
				y: Math.round(fromRect.y + hs!.ry * fromRect.height),
			}
		: anchorPoint(fromRect, edge.fromSide);
	const exitAnchor = hasHotspot ? hotspotExitPoint(fromRect, start, edge.fromSide) : start;
	const end = anchorPoint(toRect, edge.toSide);
	const p1 = offsetPoint(exitAnchor, edge.fromSide, STUB);
	const pEnd = offsetPoint(end, edge.toSide, STUB);

	const raw: Point[] = [start, p1];
	const fromHoriz = edge.fromSide === 'left' || edge.fromSide === 'right';
	const toHoriz = edge.toSide === 'left' || edge.toSide === 'right';

	if (fromHoriz && toHoriz) {
		const forward =
			(edge.fromSide === 'right' && edge.toSide === 'left' && p1.x <= pEnd.x) ||
			(edge.fromSide === 'left' && edge.toSide === 'right' && p1.x >= pEnd.x);
		if (forward) {
			const midX = (p1.x + pEnd.x) / 2;
			raw.push({ x: midX, y: p1.y }, { x: midX, y: pEnd.y });
		} else {
			const clearY =
				p1.y <= pEnd.y
					? Math.min(fromRect.y, toRect.y) - 36
					: Math.max(fromRect.y + fromRect.height, toRect.y + toRect.height) + 36;
			raw.push({ x: p1.x, y: clearY }, { x: pEnd.x, y: clearY });
		}
	} else if (!fromHoriz && !toHoriz) {
		const forward =
			(edge.fromSide === 'bottom' && edge.toSide === 'top' && p1.y <= pEnd.y) ||
			(edge.fromSide === 'top' && edge.toSide === 'bottom' && p1.y >= pEnd.y);
		if (forward) {
			const midY = (p1.y + pEnd.y) / 2;
			raw.push({ x: p1.x, y: midY }, { x: pEnd.x, y: midY });
		} else {
			const clearX = Math.max(fromRect.x + fromRect.width, toRect.x + toRect.width) + 36;
			raw.push({ x: clearX, y: p1.y }, { x: clearX, y: pEnd.y });
		}
	} else if (fromHoriz && !toHoriz) {
		const backtracks =
			(edge.fromSide === 'left' && pEnd.x > p1.x) ||
			(edge.fromSide === 'right' && pEnd.x < p1.x);
		if (backtracks) {
			raw.push({ x: p1.x, y: pEnd.y });
		} else {
			raw.push({ x: pEnd.x, y: p1.y });
		}
	} else {
		const backtracks =
			(edge.fromSide === 'top' && pEnd.y > p1.y) ||
			(edge.fromSide === 'bottom' && pEnd.y < p1.y);
		if (backtracks) {
			raw.push({ x: pEnd.x, y: p1.y });
		} else {
			raw.push({ x: p1.x, y: pEnd.y });
		}
	}

	raw.push(pEnd, end);
	const points = dedupePoints(raw);
	const prev = points[points.length - 2] ?? start;
	const arrowAngle = Math.atan2(end.y - prev.y, end.x - prev.x) * (180 / Math.PI);
	const mid = longestSegmentMidpoint(points);

	return {
		edge,
		points,
		path: buildRoundedPolylinePath(points),
		start,
		end,
		arrowAngle,
		labelX: mid.x,
		labelY: mid.y,
		hasHotspot,
	};
}

export function routeDraftArrow(start: Point, fromSide: FlowEdgeSide, cursor: Point): { path: string; angle: number } {
	const p1 = offsetPoint(start, fromSide, 22);
	const points = dedupePoints([start, p1, { x: cursor.x, y: p1.y }, cursor]);
	const prev = points[points.length - 2] ?? start;
	return {
		path: buildRoundedPolylinePath(points),
		angle: Math.atan2(cursor.y - prev.y, cursor.x - prev.x) * (180 / Math.PI),
	};
}
