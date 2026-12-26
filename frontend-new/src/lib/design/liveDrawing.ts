export interface PenElement {
	id?: string;
	type?: string;
	name?: string;
	content?: unknown;
	children?: PenElement[];
	[property: string]: unknown;
}

export interface DesignPart {
	path: number[];
	node: PenElement;
}

export interface DesignDrawingEvent {
	kind: 'DesignDrawing';
	version: number;
	direction_id: string;
	screen_id: string;
	step: number;
	variables?: Record<string, unknown>;
	parts: DesignPart[];
}

export interface LiveArtboard {
	directionId: string;
	step: number;
	frame: PenElement;
	newest: PenElement;
	variables: Record<string, unknown>;
}

export interface LivePen {
	screenId: string;
	stops: number;
}

export interface LiveDrawing {
	version: number;
	artboards: Record<string, LiveArtboard>;
	pen: LivePen | null;
}

const STOPS_PER_DESIGN = 16;

export function applyDrawing(before: LiveDrawing | null, event: DesignDrawingEvent): LiveDrawing {
	if (before && event.version < before.version) return before;
	const live: LiveDrawing = before?.version === event.version ? before : { version: event.version, artboards: {}, pen: null };
	const artboard = live.artboards[event.screen_id];
	const isWhole = event.parts.some((part) => part.path.length === 0);
	if (!isWhole && event.step !== (artboard?.step ?? 0) + 1) return live;

	const frame = event.parts.reduce<PenElement>((drawn, part) => place(drawn, part.path, part.node), artboard?.frame ?? {});
	const newest = event.parts.at(-1)?.node;
	return {
		version: event.version,
		artboards: {
			...live.artboards,
			[event.screen_id]: { directionId: event.direction_id, step: event.step, frame, newest: newest ? lastElement(newest) : frame, variables: event.variables ?? artboard?.variables ?? {} },
		},
		pen: movePen(live.pen, event.screen_id),
	};
}

function place(parent: PenElement, path: number[], node: PenElement): PenElement {
	const [at, ...deeper] = path;
	if (at === undefined) return node;
	const children = [...(parent.children ?? [])];
	if (at > children.length) return parent;
	children[at] = deeper.length > 0 ? place(children[at] ?? {}, deeper, node) : node;
	return { ...parent, children };
}

function movePen(pen: LivePen | null, screenId: string): LivePen {
	if (pen && (pen.screenId === screenId || pen.stops < STOPS_PER_DESIGN)) return { ...pen, stops: pen.stops + 1 };
	return { screenId, stops: 1 };
}

function lastElement(node: PenElement): PenElement {
	const last = node.children?.at(-1);
	return last ? lastElement(last) : node;
}

export function newestElement(live: LiveDrawing, onScreen: string | null): PenElement | null {
	if (onScreen) return live.artboards[onScreen]?.newest ?? null;
	const underPen = live.pen ? live.artboards[live.pen.screenId] : undefined;
	return (underPen ?? Object.values(live.artboards)[0])?.newest ?? null;
}

export function stillBeingDrawn(live: LiveDrawing, undrawn: string[]): LiveDrawing {
	return { ...live, artboards: Object.fromEntries(Object.entries(live.artboards).filter(([, artboard]) => undrawn.includes(artboard.directionId))) };
}

export function withLiveArtboards(savedPen: string | null, live: LiveDrawing | null, version: number | null, stillDrawing: string[]): string | null {
	if (!savedPen || !live || live.version !== version) return savedPen;
	const shown = Object.entries(stillBeingDrawn(live, stillDrawing).artboards);
	if (shown.length === 0) return savedPen;
	let doc: { variables?: Record<string, unknown>; children?: PenElement[] };
	try {
		doc = JSON.parse(savedPen);
	} catch {
		return savedPen;
	}
	const frames = new Map(shown.map(([screenId, artboard]) => [screenId, artboard.frame]));
	return JSON.stringify({
		...doc,
		variables: Object.assign({}, doc.variables, ...shown.map(([, artboard]) => artboard.variables)),
		children: doc.children?.map((saved) => frames.get(saved.id ?? '') ?? saved),
	});
}
