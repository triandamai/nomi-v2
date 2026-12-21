import { describe, expect, it } from 'vitest';
import {
	TOOLBAR_MODES,
	formatCommentPrompt,
	formatElementContext,
	formatTextEditPrompt,
	groupCommentThreads,
	isEditableTarget,
	mapShortcutToMode,
	normalizeRoutePath,
	parseCommentPin,
	parseElementSelected,
	parseTextEdited,
	type PreviewComment,
} from './previewToolbar';

const comment = (patch: Partial<PreviewComment> = {}): PreviewComment => ({
	id: 'c1',
	project_id: 'p1',
	parent_id: null,
	author_id: 'u1',
	author_name: 'Maya',
	route_path: '/',
	selector: 'main > h1',
	design_id: null,
	x_pct: 42.5,
	y_pct: 18.2,
	body: 'Make this heading bolder.',
	status: 'open',
	resolved_by: null,
	resolved_at: null,
	created_at: '2026-12-18T10:00:00Z',
	...patch,
});

describe('TOOLBAR_MODES', () => {
	it('defines browse plus T, S, D, C modes in order', () => {
		expect(TOOLBAR_MODES.map((m) => m.id)).toEqual(['browse', 'text', 'select', 'draw', 'comment']);
		expect(TOOLBAR_MODES.map((m) => m.shortcut)).toEqual(['Esc', 'T', 'S', 'D', 'C']);
	});
});

describe('isEditableTarget', () => {
	it('detects inputs, textareas, selects, and contentEditable elements', () => {
		expect(isEditableTarget({ tagName: 'INPUT' })).toBe(true);
		expect(isEditableTarget({ tagName: 'textarea' })).toBe(true);
		expect(isEditableTarget({ tagName: 'SELECT' })).toBe(true);
		expect(isEditableTarget({ tagName: 'DIV', isContentEditable: true })).toBe(true);
		expect(isEditableTarget({ tagName: 'DIV', getAttribute: (name: string) => (name === 'contenteditable' ? 'true' : null) })).toBe(true);
		expect(isEditableTarget({ tagName: 'DIV', isContentEditable: false })).toBe(false);
		expect(isEditableTarget({ tagName: 'BUTTON' })).toBe(false);
		expect(isEditableTarget(null)).toBe(false);
	});
});

describe('mapShortcutToMode', () => {
	it('maps T, S, D, C and Escape case-insensitively', () => {
		expect(mapShortcutToMode({ key: 't' })).toBe('text');
		expect(mapShortcutToMode({ key: 'T' })).toBe('text');
		expect(mapShortcutToMode({ key: 's' })).toBe('select');
		expect(mapShortcutToMode({ key: 'd' })).toBe('draw');
		expect(mapShortcutToMode({ key: 'c' })).toBe('comment');
		expect(mapShortcutToMode({ key: 'Escape' })).toBe('browse');
		expect(mapShortcutToMode({ key: 'x' })).toBeNull();
	});

	it('ignores shortcuts with modifier keys or while typing in editable elements', () => {
		expect(mapShortcutToMode({ key: 'c', metaKey: true })).toBeNull();
		expect(mapShortcutToMode({ key: 's', ctrlKey: true })).toBeNull();
		expect(mapShortcutToMode({ key: 'd', altKey: true })).toBeNull();
		expect(mapShortcutToMode({ key: 't', target: { tagName: 'INPUT' } })).toBeNull();
		expect(mapShortcutToMode({ key: 's', target: { tagName: 'TEXTAREA' } })).toBeNull();
		expect(mapShortcutToMode({ key: 'c', target: { tagName: 'DIV', isContentEditable: true } })).toBeNull();
		expect(mapShortcutToMode({ key: 'Escape', target: { tagName: 'TEXTAREA' } })).toBeNull();
	});
});

describe('bridge message parsers', () => {
	it('parses valid element-selected payloads and rejects invalid ones', () => {
		expect(
			parseElementSelected({
				type: 'nomi:element-selected',
				selector: 'header nav a.cta',
				designId: 'hero-cta',
				tag: 'A',
				textSnippet: 'Start free trial',
				rect: { top: 20, left: 40, width: 140, height: 40 },
			}),
		).toEqual({
			selector: 'header nav a.cta',
			designId: 'hero-cta',
			tag: 'a',
			textSnippet: 'Start free trial',
			rect: { top: 20, left: 40, width: 140, height: 40 },
		});
		expect(parseElementSelected({ type: 'nomi:preview-state' })).toBeNull();
		expect(parseElementSelected({ type: 'nomi:element-selected', selector: '' })).toBeNull();
		expect(parseElementSelected(null)).toBeNull();
	});

	it('parses valid text-edited payloads and rejects unchanged or invalid ones', () => {
		expect(
			parseTextEdited({
				type: 'nomi:text-edited',
				selector: 'h1.hero',
				designId: 'hero-title',
				before: 'Old headline',
				after: 'New headline',
			}),
		).toEqual({
			selector: 'h1.hero',
			designId: 'hero-title',
			before: 'Old headline',
			after: 'New headline',
		});
		expect(parseTextEdited({ type: 'nomi:text-edited', selector: 'h1', before: 'Same', after: 'Same' })).toBeNull();
		expect(parseTextEdited({ type: 'nomi:text-edited', selector: '', before: 'a', after: 'b' })).toBeNull();
		expect(parseTextEdited({ type: 'other' })).toBeNull();
	});

	it('parses and clamps comment-pin coordinates', () => {
		expect(
			parseCommentPin({
				type: 'nomi:comment-pin',
				routePath: '/pricing/',
				xPct: 120,
				yPct: -5,
				selector: 'section.tiers',
				designId: 'pricing-grid',
			}),
		).toEqual({
			routePath: '/pricing',
			xPct: 100,
			yPct: 0,
			selector: 'section.tiers',
			designId: 'pricing-grid',
		});
		expect(parseCommentPin({ type: 'nomi:comment-pin', xPct: Number.NaN, yPct: 10 })).toBeNull();
		expect(parseCommentPin({ type: 'other' })).toBeNull();
	});
});

describe('normalizeRoutePath', () => {
	it('normalizes empty, query, hash, and trailing slashes', () => {
		expect(normalizeRoutePath(null)).toBe('/');
		expect(normalizeRoutePath('')).toBe('/');
		expect(normalizeRoutePath('/')).toBe('/');
		expect(normalizeRoutePath('/pricing/')).toBe('/pricing');
		expect(normalizeRoutePath('about?ref=nav#team')).toBe('/about');
	});
});

describe('groupCommentThreads', () => {
	it('groups replies under parent_id, filters by route, and sorts chronologically', () => {
		const comments: PreviewComment[] = [
			comment({ id: 'r2', parent_id: 'c1', body: 'Second reply', created_at: '2026-12-18T10:05:00Z' }),
			comment({ id: 'c2', route_path: '/pricing', body: 'Pricing note', created_at: '2026-12-18T10:02:00Z' }),
			comment({ id: 'c1', route_path: '/', body: 'First root', created_at: '2026-12-18T10:00:00Z' }),
			comment({ id: 'r1', parent_id: 'c1', body: 'First reply', created_at: '2026-12-18T10:03:00Z' }),
			comment({ id: 'c3', route_path: null, body: 'Root with null path', created_at: '2026-12-18T10:04:00Z' }),
		];

		const homeThreads = groupCommentThreads(comments, '/');
		expect(homeThreads.map((t) => ({ number: t.number, id: t.root.id, replies: t.replies.map((r) => r.id) }))).toEqual([
			{ number: 1, id: 'c1', replies: ['r1', 'r2'] },
			{ number: 2, id: 'c3', replies: [] },
		]);

		const pricingThreads = groupCommentThreads(comments, '/pricing/');
		expect(pricingThreads.map((t) => t.root.id)).toEqual(['c2']);

		const allThreads = groupCommentThreads(comments);
		expect(allThreads.map((t) => t.root.id)).toEqual(['c1', 'c2', 'c3']);
	});
});

describe('prompt formatting helpers', () => {
	it('formats element selection context with design id and snippet', () => {
		const text = formatElementContext({
			selector: 'button.signup',
			designId: 'btn-signup',
			tag: 'button',
			textSnippet: 'Get started',
			rect: null,
		});
		expect(text).toContain('<button>');
		expect(text).toContain('button.signup');
		expect(text).toContain('btn-signup');
		expect(text).toContain('Get started');
	});

	it('formats text edit prompt with before and after values', () => {
		const text = formatTextEditPrompt({
			selector: 'main > h1',
			designId: null,
			before: 'Welcome',
			after: 'Build faster today',
		});
		expect(text).toContain('main > h1');
		expect(text).toContain('Welcome');
		expect(text).toContain('Build faster today');
	});

	it('formats comment thread prompt including replies and route', () => {
		const text = formatCommentPrompt({
			number: 3,
			root: comment({ route_path: '/pricing', selector: '.card', body: 'Align buttons to bottom' }),
			replies: [comment({ id: 'r1', parent_id: 'c1', author_name: 'Rafi', body: 'Especially on mobile' })],
		});
		expect(text).toContain('#3');
		expect(text).toContain('/pricing');
		expect(text).toContain('.card');
		expect(text).toContain('Align buttons to bottom');
		expect(text).toContain('Especially on mobile');
	});
});
