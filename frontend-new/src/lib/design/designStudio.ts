// The Design Studio: a chat's design previews (backend routes::design_studio), shown in a frame
// that has an origin of its own. The frame's page talks to the Studio only through messages,
// and nothing it says is taken on trust.

export type StudioElementKind = 'section' | 'component' | 'element';
export type StudioElement = { id: string; kind: StudioElementKind; label: string; pages: string[] };
export type StudioPage = { path: string; title: string };
export type StudioColour = { name: string; hex: string };
export type StudioTypography = { heading: string; body: string };
export type StudioDirection = {
	id: string;
	name: string;
	summary: string;
	rationale: string;
	trade_offs: string[];
	palette: StudioColour[];
	typography: StudioTypography;
	layout: string;
	imagery?: string | null;
	recommended?: boolean;
};
export type StudioDirectionSet = {
	version: number;
	brief_version: number | null;
	directions: StudioDirection[];
};
export type StudioPreview = {
	version: number;
	direction_id: string;
	title: string;
	/** What it is: a design, a deck, a video or an asset. */
	kind?: 'design' | 'deck' | 'video' | 'asset';
	pages: StudioPage[];
	elements: StudioElement[];
	/** The unguessable name the version's files are served under. */
	preview_token: string;
	published_url: string | null;
	/** Why it isn't published outside Nomi, when its newest publish failed. */
	publish_error?: string | null;
	/** Its OpenPencil `.pen` files, served beside its pages; the canvas draws them. */
	pen_files?: string[];
	drawing?: string[];
	created_at: string;
};
/** What publishing a version again came to. */
export type StudioPublishOutcome = { version: number; published_url: string | null; publish_error: string | null };
export type FeedbackLevel = 'global' | 'page' | 'section' | 'component' | 'element' | 'interaction';
/** A point inside what feedback is about: x across and y down, each from 0 to 1. */
export type StudioPin = { x: number; y: number };
export type StudioFeedback = {
	id: string;
	/** Its place in the chat's feedback: what Sora and the person call it. */
	number: number;
	/** The version it was given on. */
	version: number;
	level: FeedbackLevel;
	page: string | null;
	element_id: string | null;
	body: string;
	pin: StudioPin | null;
	status: 'open' | 'resolved';
	resolved_in_version: number | null;
	resolution: string | null;
	created_at: string;
	resolved_at: string | null;
};
/** The version the person said is the design to build. */
export type StudioApproval = { version: number; note: string | null; user_id?: string; created_at: string };
export const newerApproval = (here: StudioApproval | null, saved: StudioApproval | null): StudioApproval | null =>
	here && saved ? (Date.parse(saved.created_at) > Date.parse(here.created_at) ? saved : here) : (here ?? saved);
export type StudioSelectAndBuildOutcome = {
	approval: StudioApproval;
	handoff_version: number;
	direction_id: string;
	delegated_to: 'coding' | 'design';
	project_id: string | null;
};
export type StudioSwapPaletteOutcome = {
	version: number;
	palette_id: string;
	palette_name: string;
	updated_tokens: number;
};
export type PalettePresetItem = {
	id: string;
	name: string;
	mode: 'light' | 'dark';
	swatches: [string, string, string];
};
export const STUDIO_PALETTE_PRESETS: PalettePresetItem[] = [
	{ id: 'warm-editorial', name: 'Warm Editorial', mode: 'light', swatches: ['#FAF7F2', '#1C1917', '#B45309'] },
	{ id: 'clean-swiss', name: 'Clean Swiss', mode: 'light', swatches: ['#FFFFFF', '#09090B', '#2563EB'] },
	{ id: 'obsidian-craft', name: 'Obsidian Craft', mode: 'dark', swatches: ['#0F1115', '#F4F4F5', '#F59E0B'] },
	{ id: 'botanical-sage', name: 'Botanical Sage', mode: 'light', swatches: ['#F6F8F5', '#18241C', '#2F6F4E'] },
	{ id: 'indigo-studio', name: 'Indigo Studio', mode: 'light', swatches: ['#F8F9FC', '#111827', '#4F46E5'] },
	{ id: 'terracotta-warm', name: 'Terracotta Warm', mode: 'light', swatches: ['#FBF6F0', '#261C15', '#C2410C'] },
	{ id: 'nordic-slate', name: 'Nordic Slate', mode: 'light', swatches: ['#F4F6F8', '#0F172A', '#0284C7'] },
	{ id: 'emerald-fintech', name: 'Emerald Fintech', mode: 'light', swatches: ['#F7FAF8', '#0B1F17', '#059669'] },
];
export type StudioResponse = {
	directions?: StudioDirectionSet | null;
	previews: StudioPreview[];
	feedback: StudioFeedback[];
	approval: StudioApproval | null;
	app_exists: boolean;
};

/** Who a message is from: the preview's page, or the Studio around it. */
export const PREVIEW_SOURCE = 'nomi-design-preview';
export const STUDIO_SOURCE = 'nomi-design-studio';

export type Device = 'desktop' | 'tablet' | 'phone';
/** How wide each device shows the preview, in CSS pixels; a desktop takes the room there is. */
export const DEVICE_WIDTHS: Record<Device, number | null> = { desktop: null, tablet: 768, phone: 390 };
/** Explicit pixel width for each device artboard on the 2D spatial canvas. */
export const CANVAS_ARTBOARD_WIDTHS: Record<Device, number> = { desktop: 1120, tablet: 768, phone: 390 };
/**
 * What a click on the canvas does, as in a design tool: move pans it, select picks an element,
 * comment drops a pin with feedback on what it lands on, edit opens what it lands on for changing.
 */
export type CanvasTool = 'move' | 'select' | 'comment' | 'edit';
/** The key that picks each tool (Figma's: V select, H hand, C comment). */
export const CANVAS_TOOL_KEYS: Record<string, CanvasTool> = { v: 'select', h: 'move', c: 'comment', e: 'edit' };

/** The tool a key press picks, or null when it picks none or the person is typing. */
export function toolForKey(event: { key: string; metaKey?: boolean; ctrlKey?: boolean; altKey?: boolean; target?: EventTarget | null }): CanvasTool | null {
	if (event.metaKey || event.ctrlKey || event.altKey) return null;
	const target = event.target as { tagName?: string; isContentEditable?: boolean } | null | undefined;
	const tag = target?.tagName?.toLowerCase();
	if (tag === 'input' || tag === 'textarea' || tag === 'select' || target?.isContentEditable) return null;
	return CANVAS_TOOL_KEYS[event.key.toLowerCase()] ?? null;
}
export const MIN_ZOOM = 0.25;
export const MAX_ZOOM = 2;
export const ZOOM_STEP = 0.25;

const ENTRY_PAGE = 'index.html';
/** The most of an element's text the Studio keeps. */
const TEXT_CHARS = 120;
const TAG = /^[a-z][a-z0-9-]{0,19}$/;

/** Where a page of a version is served, for the frame. A page the version doesn't have opens its first. */
export function previewUrl(preview: StudioPreview, page: string = ENTRY_PAGE): string {
	const known = preview.pages.some((p) => p.path === page) ? page : ENTRY_PAGE;
	return `/design-preview/${preview.preview_token}/${known}`;
}

/** Where one of a version's `.pen` files is served. */
export function penUrl(preview: StudioPreview, path: string): string {
	return `/design-preview/${preview.preview_token}/${path}`;
}

/**
 * One `.pen` document from a version's `.pen` files: their frames side by side, their
 * variables together and their themes joined (an axis several files declare keeps each value
 * once, in the order first seen; a variable's per-theme values only resolve when the document
 * declares its themes). Null when none of them reads as a document with frames.
 */
export function mergePenDocuments(contents: string[]): string | null {
	const children: unknown[] = [];
	let variables: Record<string, unknown> | unknown[] | null = null;
	let version = '1.0';
	const themes: Record<string, string[]> = {};
	for (const content of contents) {
		let doc: unknown;
		try {
			doc = JSON.parse(content.replace(/^\uFEFF/, ''));
		} catch {
			continue;
		}
		if (typeof doc !== 'object' || doc === null) continue;
		const pen = doc as { version?: unknown; children?: unknown; pages?: unknown; variables?: unknown; themes?: unknown };
		let docChildren: unknown[] = Array.isArray(pen.children) ? pen.children : [];
		if (docChildren.length === 0 && Array.isArray(pen.pages)) {
			docChildren = pen.pages.flatMap((page) =>
				page && typeof page === 'object' && Array.isArray((page as { children?: unknown }).children)
					? ((page as { children: unknown[] }).children)
					: []
			);
		}
		const validChildren = docChildren.filter((child) => child !== null && typeof child === 'object');
		if (validChildren.length === 0) continue;
		if (typeof pen.version === 'string') version = pen.version;
		children.push(...validChildren);
		if (Array.isArray(pen.variables)) variables = [...(Array.isArray(variables) ? variables : []), ...pen.variables];
		else if (pen.variables && typeof pen.variables === 'object') variables = { ...(variables && !Array.isArray(variables) ? variables : {}), ...(pen.variables as Record<string, unknown>) };
		if (pen.themes && typeof pen.themes === 'object' && !Array.isArray(pen.themes)) {
			for (const [axis, values] of Object.entries(pen.themes as Record<string, unknown>)) {
				if (!Array.isArray(values)) continue;
				const known = (themes[axis] ??= []);
				for (const value of values) if (typeof value === 'string' && !known.includes(value)) known.push(value);
			}
		}
	}
	if (children.length === 0) return null;
	return JSON.stringify({
		version,
		...(Object.keys(themes).length > 0 ? { themes } : {}),
		...(variables ? { variables } : {}),
		children
	});
}

/** Where a version's `.pen` canvas stands: still coming, ready to draw, or why it can't be drawn. */
export type PenLoad =
	| { state: 'loading' }
	| { state: 'ready'; json: string }
	| { state: 'failed'; reason: 'unreachable' | 'unreadable'; status: number | null };

/**
 * A version's `.pen` files as one document. A file that doesn't arrive makes the whole canvas
 * unreachable (with the answer's status, when there was one), so a part of the design is never
 * drawn as if it were all of it; files that arrive without frames make it unreadable.
 */
export async function loadPenDocument(
	preview: StudioPreview,
	fetchFn: (url: string) => Promise<Response> = fetch
): Promise<Exclude<PenLoad, { state: 'loading' }>> {
	const paths = (preview.pen_files?.length ?? 0) > 0 ? preview.pen_files! : isPenPreview(preview) ? ['canvas.pen'] : [];
	const contents: string[] = [];
	for (const path of paths) {
		let answer: Response;
		try {
			answer = await fetchFn(penUrl(preview, path));
		} catch {
			return { state: 'failed', reason: 'unreachable', status: null };
		}
		if (!answer.ok) return { state: 'failed', reason: 'unreachable', status: answer.status };
		contents.push(await answer.text());
	}
	const json = mergePenDocuments(contents);
	return json ? { state: 'ready', json } : { state: 'failed', reason: 'unreadable', status: null };
}

/** Whether a version is drawn from `.pen` files rather than shown as HTML pages. */
export function isPenPreview(preview: StudioPreview | null): boolean {
	if (!preview) return false;
	return (preview.pen_files?.length ?? 0) > 0 || !preview.pages.some((p) => p.path.endsWith('.html'));
}

export function openingDirection(directions: StudioDirection[], undrawn: string[]): StudioDirection | undefined {
	const drawn = directions.filter((direction) => !undrawn.includes(direction.id));
	const choices = drawn.length > 0 ? drawn : directions;
	return choices.find((direction) => direction.recommended) ?? choices[0];
}

/** The version asked for (`?version=2`), else the newest; null when there are none. */
export function pickVersion(previews: StudioPreview[], wanted: string | null): StudioPreview | null {
	const asked = previews.find((p) => String(p.version) === wanted);
	return asked ?? previews.reduce<StudioPreview | null>((newest, p) => (!newest || p.version > newest.version ? p : newest), null);
}

export function versionsNewestFirst(previews: StudioPreview[]): StudioPreview[] {
	return [...previews].sort((a, b) => b.version - a.version);
}

export function elementsOnPage(preview: StudioPreview, page: string): StudioElement[] {
	return preview.elements.filter((element) => element.pages.includes(page));
}

/** Tells the preview whether a click picks an element or does what the page does. */
export function modeMessage(select: boolean) {
	return { source: STUDIO_SOURCE, type: 'mode' as const, select };
}

/** Tells the preview which element to outline; null clears it. */
export function highlightMessage(id: string | null) {
	return { source: STUDIO_SOURCE, type: 'highlight' as const, id };
}

/** An element the person picked in the preview. */
export type Selection = { id: string; page: string; kind: StudioElementKind; label: string; tag: string; text: string; point: StudioPin | null };
export type PreviewMessage = { type: 'ready'; page: string } | { type: 'select'; selection: Selection };

/**
 * What the preview's page said, if it is something the Studio understands about this version:
 * a page the version has, and an element its manifest lists. Anything else is null. The
 * element's kind and label come from the manifest, never from the message.
 */
export function readPreviewMessage(data: unknown, preview: StudioPreview): PreviewMessage | null {
	if (typeof data !== 'object' || data === null) return null;
	const said = data as Record<string, unknown>;
	if (said.source !== PREVIEW_SOURCE) return null;
	const page = said.page;
	if (typeof page !== 'string' || !preview.pages.some((p) => p.path === page)) return null;
	if (said.type === 'ready') return { type: 'ready', page };
	if (said.type !== 'select') return null;
	const element = preview.elements.find((e) => e.id === said.id);
	if (!element) return null;
	const tag = typeof said.tag === 'string' && TAG.test(said.tag) ? said.tag : '';
	const text = typeof said.text === 'string' ? said.text.slice(0, TEXT_CHARS) : '';
	return { type: 'select', selection: { id: element.id, page, kind: element.kind, label: element.label, tag, text, point: pointOf(said.point) } };
}

const inside = (value: unknown): value is number => typeof value === 'number' && value >= 0 && value <= 1;

function pointOf(point: unknown): StudioPin | null {
	if (typeof point !== 'object' || point === null) return null;
	const { x, y } = point as Record<string, unknown>;
	return inside(x) && inside(y) ? { x, y } : null;
}

/** What feedback is about, as the person picks it: everything, the page on screen, or the selected element. */
export type FeedbackScope = 'global' | 'page' | 'element';
export type FeedbackDraft = { version: number; level: FeedbackLevel; page?: string; element_id?: string; body: string; pin?: StudioPin };

/**
 * The feedback to send, or null when there is nothing to say or nothing picked to say it about.
 * `interaction` is for how the page or the element behaves rather than how it looks.
 */
export function feedbackDraft(input: { version: number; scope: FeedbackScope; page: string; selection: Selection | null; interaction: boolean; body: string }): FeedbackDraft | null {
	const body = input.body.trim();
	if (!body) return null;
	const { version, page, selection } = input;
	if (input.scope === 'global') return { version, level: 'global', body };
	if (input.scope === 'page') return { version, level: input.interaction ? 'interaction' : 'page', page, body };
	if (!selection || selection.page !== page) return null;
	const draft: FeedbackDraft = { version, level: input.interaction ? 'interaction' : selection.kind, page, element_id: selection.id, body };
	if (selection.point && !input.interaction) draft.pin = selection.point;
	return draft;
}

/** The feedback no version has dealt with yet, newest first. */
export function openFeedback(feedback: StudioFeedback[]): StudioFeedback[] {
	return feedback.filter((f) => f.status === 'open').sort((a, b) => b.number - a.number);
}

export function feedbackTarget(feedback: StudioFeedback): { level: FeedbackLevel; page: string | null; element: string | null } {
	return { level: feedback.level, page: feedback.page, element: feedback.element_id };
}

/** A numbered mark on an element of the preview. */
export type Annotation = { id: string; number: number; pin: StudioPin | null };

/**
 * The marks for a page of a version: open feedback about an element the page still has, whichever
 * version it was given on (an element keeps its id from one version to the next).
 */
export function annotationsOn(feedback: StudioFeedback[], preview: StudioPreview, page: string): Annotation[] {
	const here = new Set(elementsOnPage(preview, page).map((element) => element.id));
	return feedback
		.filter((f) => f.status === 'open' && f.element_id !== null && here.has(f.element_id))
		.map((f) => ({ id: f.element_id as string, number: f.number, pin: f.pin ? { x: f.pin.x, y: f.pin.y } : null }));
}

/** Tells the preview which elements to mark with a feedback number. */
export function annotateMessage(items: Annotation[]) {
	return { source: STUDIO_SOURCE, type: 'annotate' as const, items };
}

/** The designer in the crew, as a message addresses her. */
const DESIGNER = 'Sora';

/**
 * The chat message that asks Sora for a new version: the person's words when they gave some,
 * else a request for the feedback still waiting, by number. Null when there is nothing to ask.
 */
export function refineMessage(words: string, feedback: StudioFeedback[], fallback: (numbers: string) => string): string | null {
	const said = words.trim();
	if (said) return `@${DESIGNER} ${said}`;
	const waiting = feedback.filter((f) => f.status === 'open').sort((a, b) => a.number - b.number);
	if (waiting.length === 0) return null;
	return `@${DESIGNER} ${fallback(waiting.map((f) => `#${f.number}`).join(', '))}`;
}

/**
 * The version to show next to `current`: the one picked, else the version before it, else the
 * one after. Null when there is no other version.
 */
export function compareWith(previews: StudioPreview[], current: StudioPreview, picked: number | null): StudioPreview | null {
	const others = previews.filter((p) => p.version !== current.version).sort((a, b) => a.version - b.version);
	const asked = others.find((p) => p.version === picked);
	if (asked) return asked;
	const before = others.filter((p) => p.version < current.version);
	return before[before.length - 1] ?? others[0] ?? null;
}

/** Clamps a canvas zoom scale between 25% and 200%, rounded to two decimal places. */
export function clampZoom(zoom: number): number {
	if (!Number.isFinite(zoom)) return 1;
	const clamped = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
	return Math.round(clamped * 100) / 100;
}

/** Steps the canvas zoom in or out by 25%. */
export function zoomStep(zoom: number, direction: 'in' | 'out'): number {
	return clampZoom(zoom + (direction === 'in' ? ZOOM_STEP : -ZOOM_STEP));
}

/** Formats a canvas zoom ratio as a mono percentage label (`75%`, `100%`). */
export function zoomLabel(zoom: number): string {
	return `${Math.round(clampZoom(zoom) * 100)}%`;
}

/** Computes a zoom scale that fits `contentWidth` inside `viewportWidth` with breathing room. */
export function fitZoom(viewportWidth: number, contentWidth: number): number {
	if (!Number.isFinite(viewportWidth) || !Number.isFinite(contentWidth) || viewportWidth <= 0 || contentWidth <= 0) return 1;
	const usable = Math.max(240, viewportWidth - 64);
	return clampZoom(Math.min(1, usable / contentWidth));
}

const SYSTEM_PAGE_RE = /(?:^|\/|-|_)(?:design-?system|style-?guide|tokens|components|ui-?kit)(?:\.html|\/|$)/i;
const SYSTEM_TITLE_RE = /\b(?:design\s+system|style\s*guide|tokens|component\s+library|ui\s+kit)\b/i;

/** Whether a preview page is a dedicated Design System / token specimen page. */
export function isDesignSystemPage(page: StudioPage): boolean {
	return SYSTEM_PAGE_RE.test(page.path) || SYSTEM_TITLE_RE.test(page.title);
}

/** Splits a version's pages into dedicated design-system pages and app-flow pages. */
export function splitCanvasPages(pages: StudioPage[]): { systemPages: StudioPage[]; flowPages: StudioPage[] } {
	const systemPages = pages.filter(isDesignSystemPage);
	const flowPages = pages.filter((page) => !isDesignSystemPage(page));
	if (flowPages.length === 0 && systemPages.length > 0) {
		return { systemPages: [], flowPages: pages };
	}
	return { systemPages, flowPages };
}

/** Finds the direction in `set` that matches `preview.direction_id`, or the recommended/first direction. */
export function activeDirectionForPreview(set: StudioDirectionSet | null | undefined, preview: StudioPreview | null): StudioDirection | null {
	const list = set?.directions ?? [];
	if (list.length === 0) return null;
	if (preview) {
		const id = preview.direction_id.trim().toLowerCase();
		const matched = list.find((d) => d.id.toLowerCase() === id || d.name.toLowerCase() === id);
		if (matched) return matched;
	}
	return list.find((d) => d.recommended) ?? list[0] ?? null;
}

/** The chat message that picks a proposed direction so Sora builds the design system and preview. */
export function pickDirectionMessage(direction: StudioDirection): string {
	return `@${DESIGNER} Use the "${direction.name}" direction (${direction.id}) and build the design system and multi-page preview.`;
}

/** The chat message that asks Sora to adjust a proposed direction before picking. */
export function adjustDirectionMessage(direction: StudioDirection, note: string): string | null {
	const trimmed = note.trim();
	if (!trimmed) return null;
	return `@${DESIGNER} On the "${direction.name}" direction (${direction.id}): ${trimmed}`;
}

/** Creates an element feedback draft directly from a clicked selection on any artboard page. */
export function elementPinDraft(version: number, selection: Selection | null, body: string, interaction: boolean = false): FeedbackDraft | null {
	if (!selection) return null;
	return feedbackDraft({
		version,
		scope: 'element',
		page: selection.page,
		selection,
		interaction,
		body,
	});
}

