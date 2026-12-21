import type { Rect } from './routing';
import type {
	FlowEdge,
	FlowEdgeKind,
	FlowEdgeSide,
	FlowFrame,
	FlowFrameCaptures,
	FlowFrameState,
	FlowPlatform,
	FlowSection,
	FlowTheme,
	FlowViewport,
	NomiFlowDocument,
} from './types';

export interface ParsedFlowScene {
	doc: NomiFlowDocument;
	frames: FlowFrame[];
	sections: FlowSection[];
	edges: FlowEdge[];
	frameBounds: Map<string, Rect>;
	capturedCount: number;
	parseError: string | null;
}

const VALID_STATES = new Set<FlowFrameState>(['populated', 'empty', 'loading', 'error', 'mobile']);
const VALID_VIEWPORTS = new Set<FlowViewport>(['desktop', 'tablet', 'mobile']);
const VALID_PLATFORMS = new Set<FlowPlatform>(['web', 'native']);
const VALID_SIDES = new Set<FlowEdgeSide>(['top', 'right', 'bottom', 'left']);
const VALID_KINDS = new Set<FlowEdgeKind>(['happy', 'branch', 'error']);

export function cloneFlowDocument(doc: NomiFlowDocument): NomiFlowDocument {
	return JSON.parse(JSON.stringify(doc)) as NomiFlowDocument;
}

export function routeToLivePath(route: string): string {
	const cleaned = route.replace(/\/\([^)]+\)/g, '');
	return cleaned === '' ? '/' : cleaned;
}

export function resolveFrameCapturePath(frame: FlowFrame, theme: FlowTheme): string | null {
	if (!frame.captures) return null;
	return theme === 'dark'
		? frame.captures.dark ?? frame.captures.light ?? null
		: frame.captures.light ?? frame.captures.dark ?? null;
}

export function countCapturedFrames(frames: FlowFrame[]): number {
	return frames.filter((f) => Boolean(f.captures?.dark || f.captures?.light)).length;
}

export function validateNomiFlow(rawJson: string): string[] {
	const errors: string[] = [];
	let parsed: unknown;
	try {
		parsed = JSON.parse(rawJson);
	} catch (err) {
		errors.push(`Invalid JSON: ${err instanceof Error ? err.message : 'parse failed'}`);
		return errors;
	}
	if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
		errors.push('Root .flow.json document must be a JSON object');
		return errors;
	}
	const doc = parsed as Partial<NomiFlowDocument>;
	if (doc.version !== 1) {
		errors.push('Document version must be 1');
	}
	if (!doc.storyId || typeof doc.storyId !== 'string') {
		errors.push('Document must specify a storyId');
	}
	if (!doc.route || typeof doc.route !== 'string') {
		errors.push('Document must specify a route');
	}
	if (!Array.isArray(doc.frames) || doc.frames.length === 0) {
		errors.push('Document must include at least one screen frame in frames');
		return errors;
	}

	const frameIds = new Set<string>();
	for (const frame of doc.frames) {
		if (!frame || typeof frame !== 'object' || !frame.id) {
			errors.push('Every frame must have a non-empty id');
			continue;
		}
		if (frameIds.has(frame.id)) {
			errors.push(`Duplicate frame id "${frame.id}"`);
		}
		frameIds.add(frame.id);
		if (typeof frame.x !== 'number' || typeof frame.y !== 'number') {
			errors.push(`Frame "${frame.id}" must have numeric x and y coordinates`);
		}
		if (typeof frame.width !== 'number' || frame.width < 160 || typeof frame.height !== 'number' || frame.height < 160) {
			errors.push(`Frame "${frame.id}" must have width and height >= 160`);
		}
		if (!VALID_STATES.has(frame.state)) {
			errors.push(`Frame "${frame.id}" has invalid state "${String(frame.state)}"`);
		}
		if (!VALID_VIEWPORTS.has(frame.viewport)) {
			errors.push(`Frame "${frame.id}" has invalid viewport "${String(frame.viewport)}"`);
		}
		if (!VALID_PLATFORMS.has(frame.platform)) {
			errors.push(`Frame "${frame.id}" has invalid platform "${String(frame.platform)}"`);
		}
		if (frame.agents !== undefined) {
			if (!Array.isArray(frame.agents) || !frame.agents.every((a) => typeof a === 'string' && a.trim().length > 0)) {
				errors.push(`Frame "${frame.id}" agents must be an array of non-empty crew IDs`);
			}
		}
		if (frame.captures) {
			for (const [mode, rel] of Object.entries(frame.captures)) {
				if (rel && !rel.startsWith('docs/ux/flows/captures/')) {
					errors.push(`Frame "${frame.id}" ${mode} capture must live under docs/ux/flows/captures/`);
				}
			}
		}
	}

	if (!Array.isArray(doc.edges)) {
		errors.push('edges must be an array');
	} else {
		for (const edge of doc.edges) {
			if (!edge?.id) {
				errors.push('Every edge must have an id');
				continue;
			}
			if (!frameIds.has(edge.fromFrameId)) {
				errors.push(`Edge "${edge.id}" references missing fromFrameId "${edge.fromFrameId}"`);
			}
			if (!frameIds.has(edge.toFrameId)) {
				errors.push(`Edge "${edge.id}" references missing toFrameId "${edge.toFrameId}"`);
			}
			if (!VALID_SIDES.has(edge.fromSide) || !VALID_SIDES.has(edge.toSide)) {
				errors.push(`Edge "${edge.id}" has invalid fromSide/toSide`);
			}
			if (!VALID_KINDS.has(edge.kind)) {
				errors.push(`Edge "${edge.id}" has invalid kind "${String(edge.kind)}"`);
			}
			if (edge.fromHotspot !== undefined) {
				const hs = edge.fromHotspot;
				if (
					!hs ||
					typeof hs !== 'object' ||
					typeof hs.rx !== 'number' ||
					!Number.isFinite(hs.rx) ||
					hs.rx < 0 ||
					hs.rx > 1 ||
					typeof hs.ry !== 'number' ||
					!Number.isFinite(hs.ry) ||
					hs.ry < 0 ||
					hs.ry > 1
				) {
					errors.push(`Edge "${edge.id}" has invalid fromHotspot coordinates (rx, ry must be within 0..1)`);
				}
			}
		}
	}

	if (Array.isArray(doc.sections)) {
		for (const section of doc.sections) {
			for (const frameId of section.frameIds ?? []) {
				if (!frameIds.has(frameId)) {
					errors.push(`Section "${section.id}" references missing frameId "${frameId}"`);
				}
			}
		}
	}

	return errors;
}

export function parseNomiFlow(rawJson: string): ParsedFlowScene {
	try {
		const doc = JSON.parse(rawJson) as NomiFlowDocument;
		if (!doc || typeof doc !== 'object' || !Array.isArray(doc.frames)) {
			throw new Error('Flow document is missing frames');
		}
		const frames = doc.frames;
		const frameBounds = new Map<string, Rect>();
		for (const frame of frames) {
			frameBounds.set(frame.id, {
				x: frame.x,
				y: frame.y,
				width: frame.width,
				height: frame.height,
			});
		}
		const sections: FlowSection[] =
			Array.isArray(doc.sections) && doc.sections.length > 0
				? doc.sections
				: [{ id: 'sec-main', title: doc.storyId || 'Main flow', frameIds: frames.map((f) => f.id) }];
		const edges: FlowEdge[] = Array.isArray(doc.edges) ? doc.edges : [];
		return {
			doc,
			frames,
			sections,
			edges,
			frameBounds,
			capturedCount: countCapturedFrames(frames),
			parseError: null,
		};
	} catch (err) {
		const fallback: NomiFlowDocument = {
			version: 1,
			storyId: 'FLOW-00',
			route: '/',
			sections: [],
			frames: [],
			edges: [],
		};
		return {
			doc: fallback,
			frames: [],
			sections: [],
			edges: [],
			frameBounds: new Map(),
			capturedCount: 0,
			parseError: err instanceof Error ? err.message : 'Unable to parse .flow.json file',
		};
	}
}

export function moveFrame(doc: NomiFlowDocument, frameId: string, x: number, y: number): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	const frame = next.frames.find((f) => f.id === frameId);
	if (frame) {
		frame.x = Math.round(x);
		frame.y = Math.round(y);
	}
	return next;
}

export function resizeFrame(doc: NomiFlowDocument, frameId: string, width: number, height: number): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	const frame = next.frames.find((f) => f.id === frameId);
	if (frame) {
		frame.width = Math.max(240, Math.round(width));
		frame.height = Math.max(200, Math.round(height));
	}
	return next;
}

export function updateFrame(
	doc: NomiFlowDocument,
	frameId: string,
	patch: Partial<Pick<FlowFrame, 'name' | 'x' | 'y' | 'width' | 'height' | 'state' | 'viewport' | 'platform' | 'liveRoute' | 'agents' | 'caption' | 'captures'>>,
): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	const frame = next.frames.find((f) => f.id === frameId);
	if (!frame) return next;
	Object.assign(frame, patch);
	return next;
}

export function applyViewportPreview(
	doc: NomiFlowDocument,
	targetWidth: number,
	targetHeight: number,
	viewport: FlowViewport,
): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	if (next.frames.length === 0) return next;
	const origXs = [...new Set(next.frames.map((f) => Math.round(f.x)))].sort((a, b) => a - b);
	const origYs = [...new Set(next.frames.map((f) => Math.round(f.y)))].sort((a, b) => a - b);
	const gapX = viewport === 'desktop' ? 140 : 110;
	const gapY = viewport === 'desktop' ? 140 : 120;

	for (const frame of next.frames) {
		const col = Math.max(0, origXs.indexOf(Math.round(frame.x)));
		const row = Math.max(0, origYs.indexOf(Math.round(frame.y)));
		frame.x = col * (targetWidth + gapX);
		frame.y = row * (targetHeight + gapY);
		frame.width = targetWidth;
		frame.height = targetHeight;
		frame.viewport = viewport;
	}
	return next;
}

export function addFrame(
	doc: NomiFlowDocument,
	options: {
		id?: string;
		name: string;
		x: number;
		y: number;
		width: number;
		height: number;
		state: FlowFrameState;
		viewport: FlowViewport;
		platform: FlowPlatform;
		liveRoute?: string;
		caption?: string;
		captures?: FlowFrameCaptures;
		sectionId?: string;
	},
): { doc: NomiFlowDocument; frameId: string } {
	const next = cloneFlowDocument(doc);
	const frameId = options.id ?? `frame-${Date.now().toString(36)}`;
	next.frames.push({
		id: frameId,
		name: options.name,
		x: Math.round(options.x),
		y: Math.round(options.y),
		width: Math.round(options.width),
		height: Math.round(options.height),
		state: options.state,
		viewport: options.viewport,
		platform: options.platform,
		liveRoute: options.liveRoute,
		caption: options.caption,
		captures: options.captures,
	});
	const targetSection =
		(options.sectionId ? next.sections.find((s) => s.id === options.sectionId) : null) ?? next.sections[0];
	if (targetSection) {
		targetSection.frameIds.push(frameId);
	} else {
		next.sections.push({ id: 'sec-main', title: next.storyId, frameIds: [frameId] });
	}
	return { doc: next, frameId };
}

export function deleteFrame(doc: NomiFlowDocument, frameId: string): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	next.frames = next.frames.filter((f) => f.id !== frameId);
	next.edges = next.edges.filter((e) => e.fromFrameId !== frameId && e.toFrameId !== frameId);
	next.sections = next.sections.map((s) => ({
		...s,
		frameIds: s.frameIds.filter((id) => id !== frameId),
	}));
	return next;
}

export function addEdge(
	doc: NomiFlowDocument,
	input: Omit<FlowEdge, 'id'> & { id?: string },
): { doc: NomiFlowDocument; edgeId: string } {
	const next = cloneFlowDocument(doc);
	const edgeId = input.id ?? `edge-${Date.now().toString(36)}`;
	next.edges.push({ ...input, id: edgeId });
	return { doc: next, edgeId };
}

export function updateEdge(
	doc: NomiFlowDocument,
	edgeId: string,
	patch: Partial<Pick<FlowEdge, 'label' | 'kind' | 'fromSide' | 'toSide' | 'fromHotspot'>>,
): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	const edge = next.edges.find((e) => e.id === edgeId);
	if (edge) Object.assign(edge, patch);
	return next;
}

export function deleteEdge(doc: NomiFlowDocument, edgeId: string): NomiFlowDocument {
	const next = cloneFlowDocument(doc);
	next.edges = next.edges.filter((e) => e.id !== edgeId);
	return next;
}

export function importRawFlowIntoStory(
	rawJson: string,
	storyId: string,
	route: string,
): { doc: NomiFlowDocument | null; errors: string[] } {
	const errors = validateNomiFlow(rawJson);
	if (errors.length > 0) return { doc: null, errors };
	const parsed = JSON.parse(rawJson) as NomiFlowDocument;
	parsed.storyId = storyId;
	parsed.route = route;
	if (!Array.isArray(parsed.sections) || parsed.sections.length === 0) {
		parsed.sections = [{ id: `${storyId.toLowerCase()}-imported`, title: storyId, frameIds: parsed.frames.map((f) => f.id) }];
	}
	return { doc: parsed, errors: [] };
}

export function getSceneBounds(frames: FlowFrame[]): Rect {
	if (frames.length === 0) return { x: 0, y: 0, width: 1200, height: 800 };
	let minX = Infinity;
	let minY = Infinity;
	let maxX = -Infinity;
	let maxY = -Infinity;
	for (const f of frames) {
		minX = Math.min(minX, f.x);
		minY = Math.min(minY, f.y);
		maxX = Math.max(maxX, f.x + f.width);
		maxY = Math.max(maxY, f.y + f.height);
	}
	return { x: minX, y: minY, width: Math.max(1, maxX - minX), height: Math.max(1, maxY - minY) };
}

export function createStarterFlowForStory(story: {
	id: string;
	slug: string;
	title: string;
	domain: string;
	routes: string[];
	previewUrl?: string | null;
	userStory?: string;
	happyPath?: string[];
	states?: { name: string; behaviour: string }[];
}): NomiFlowDocument {
	const route = story.routes[0] ?? '/';
	const liveRoute = routeToLivePath(route);
	const slugBase = story.id.toLowerCase();
	const steps = story.happyPath && story.happyPath.length > 0
		? story.happyPath.slice(0, 2)
		: [`Open ${liveRoute} with real Indonesian builder context`, 'Complete the primary action and review feedback'];
	const emptyCaption =
		story.states?.find((s) => s.name.toLowerCase() === 'empty')?.behaviour ??
		'First-visit empty state with one clear next action.';
	const errorCaption =
		story.states?.find((s) => s.name.toLowerCase() === 'error')?.behaviour ??
		'Plain-language error state with retry and preserved input.';

	const fDesktop = `${slugBase}-desktop`;
	const fMobile = `${slugBase}-mobile`;
	const fEmpty = `${slugBase}-empty`;
	const fError = `${slugBase}-error`;

	const frames: FlowFrame[] = [
		{
			id: fDesktop,
			name: `${story.id} / Desktop · Populated`,
			x: 0,
			y: 0,
			width: 1280,
			height: 800,
			state: 'populated',
			viewport: 'desktop',
			platform: 'web',
			liveRoute,
			caption: steps[0] ?? story.title,
		},
		{
			id: fMobile,
			name: `${story.id} / Mobile · 390px`,
			x: 1420,
			y: 0,
			width: 390,
			height: 844,
			state: 'mobile',
			viewport: 'mobile',
			platform: 'web',
			liveRoute,
			caption: steps[1] ?? `Mobile reflow for ${liveRoute}`,
		},
		{
			id: fEmpty,
			name: `${story.id} / Empty state`,
			x: 0,
			y: 940,
			width: 1280,
			height: 800,
			state: 'empty',
			viewport: 'desktop',
			platform: 'web',
			liveRoute,
			caption: emptyCaption,
		},
		{
			id: fError,
			name: `${story.id} / Error state`,
			x: 1420,
			y: 940,
			width: 390,
			height: 844,
			state: 'error',
			viewport: 'mobile',
			platform: 'web',
			liveRoute,
			caption: errorCaption,
		},
	];

	return {
		version: 1,
		storyId: story.id,
		route,
		previewUrl: story.previewUrl ?? undefined,
		sections: [
			{ id: `${slugBase}-primary`, title: `${story.id} — ${story.title}`, frameIds: [fDesktop, fMobile] },
			{ id: `${slugBase}-states`, title: 'Edge & Recovery States', frameIds: [fEmpty, fError] },
		],
		frames,
		edges: [
			{
				id: `${slugBase}-e1`,
				fromFrameId: fDesktop,
				toFrameId: fMobile,
				fromSide: 'right',
				toSide: 'left',
				label: 'Mobile viewport',
				kind: 'branch',
			},
			{
				id: `${slugBase}-e2`,
				fromFrameId: fEmpty,
				toFrameId: fDesktop,
				fromSide: 'top',
				toSide: 'bottom',
				label: 'First action completes',
				kind: 'happy',
			},
			{
				id: `${slugBase}-e3`,
				fromFrameId: fDesktop,
				toFrameId: fError,
				fromSide: 'bottom',
				toSide: 'top',
				label: 'Request fails',
				kind: 'error',
			},
		],
	};
}
