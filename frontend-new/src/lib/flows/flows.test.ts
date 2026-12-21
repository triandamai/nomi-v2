import { describe, expect, it } from 'vitest';
import {
	addEdge,
	addFrame,
	applyViewportPreview,
	countCapturedFrames,
	createStarterFlowForStory,
	deleteEdge,
	deleteFrame,
	importRawFlowIntoStory,
	moveFrame,
	parseNomiFlow,
	resizeFrame,
	resolveFrameCapturePath,
	routeToLivePath,
	updateEdge,
	updateFrame,
	validateNomiFlow,
} from './document';
import { anchorPoint, buildRoundedPolylinePath, inferBestSides, routeFlowEdge } from './routing';

describe('nomi flows screenshot-captured .flow.json document model', () => {
	it('creates a valid starter .flow.json with frames and connected flow arrows', () => {
		const doc = createStarterFlowForStory({
			id: 'AUTH-02',
			slug: 'register-and-verify',
			title: 'Create an account and verify my email',
			domain: 'AUTH',
			routes: ['/(auth)/register', '/(auth)/verify'],
		});
		const json = JSON.stringify(doc);
		expect(validateNomiFlow(json)).toEqual([]);

		const scene = parseNomiFlow(json);
		expect(scene.parseError).toBeNull();
		expect(scene.frames.length).toBe(4);
		expect(scene.edges.length).toBe(3);
		expect(scene.sections.length).toBe(2);
		expect(scene.capturedCount).toBe(0);
	});

	it('rejects malformed JSON, invalid capture paths, and dangling arrow references', () => {
		expect(validateNomiFlow('{bad').length).toBeGreaterThan(0);

		const doc = createStarterFlowForStory({
			id: 'CHAT-01',
			slug: 'send-and-watch',
			title: 'Send a message',
			domain: 'CHAT',
			routes: ['/(app)/chat/[id]'],
		});
		doc.edges.push({
			id: 'broken',
			fromFrameId: 'missing-frame',
			toFrameId: doc.frames[0].id,
			fromSide: 'right',
			toSide: 'left',
			label: 'Broken',
			kind: 'error',
		});
		doc.frames[0].captures = { dark: '../escape.webp' };
		const issues = validateNomiFlow(JSON.stringify(doc));
		expect(issues.some((m) => m.includes('missing-frame'))).toBe(true);
		expect(issues.some((m) => m.includes('docs/ux/flows/captures/'))).toBe(true);
	});

	it('mutates frames, captures, and edges cleanly without mutating the source', () => {
		const base = createStarterFlowForStory({
			id: 'HOME-01',
			slug: 'home-composer',
			title: 'Start from one calm composer',
			domain: 'HOME',
			routes: ['/(app)'],
		});
		const firstId = base.frames[0].id;
		const moved = moveFrame(base, firstId, 240, 120);
		expect(base.frames[0].x).toBe(0);
		expect(moved.frames[0].x).toBe(240);
		expect(moved.frames[0].y).toBe(120);

		const updated = updateFrame(moved, firstId, {
			state: 'loading',
			liveRoute: '/',
			captures: {
				dark: 'docs/ux/flows/captures/HOME-01/desktop-dark.webp',
				light: 'docs/ux/flows/captures/HOME-01/desktop-light.webp',
			},
		});
		expect(updated.frames[0].state).toBe('loading');
		expect(countCapturedFrames(updated.frames)).toBe(1);
		expect(resolveFrameCapturePath(updated.frames[0], 'dark')).toBe('docs/ux/flows/captures/HOME-01/desktop-dark.webp');
		expect(resolveFrameCapturePath(updated.frames[0], 'light')).toBe('docs/ux/flows/captures/HOME-01/desktop-light.webp');

		const { doc: withFrame, frameId } = addFrame(updated, {
			name: 'Extra mobile state',
			x: 1960,
			y: 0,
			width: 390,
			height: 844,
			state: 'mobile',
			viewport: 'mobile',
			platform: 'web',
		});
		expect(withFrame.frames.some((f) => f.id === frameId)).toBe(true);

		const { doc: withEdge, edgeId } = addEdge(withFrame, {
			fromFrameId: firstId,
			toFrameId: frameId,
			fromSide: 'right',
			toSide: 'left',
			label: 'Open sheet',
			kind: 'branch',
		});
		const editedEdge = updateEdge(withEdge, edgeId, { label: 'Tap CTA', kind: 'happy' });
		expect(editedEdge.edges.find((e) => e.id === edgeId)?.label).toBe('Tap CTA');

		const withoutEdge = deleteEdge(editedEdge, edgeId);
		expect(withoutEdge.edges.some((e) => e.id === edgeId)).toBe(false);

		const pruned = deleteFrame(withEdge, frameId);
		expect(pruned.frames.some((f) => f.id === frameId)).toBe(false);
		expect(pruned.edges.some((e) => e.toFrameId === frameId)).toBe(false);
	});

	it('maps SvelteKit grouped routes to live paths cleanly', () => {
		expect(routeToLivePath('/(auth)/register')).toBe('/register');
		expect(routeToLivePath('/(app)')).toBe('/');
		expect(routeToLivePath('/(app)/projects')).toBe('/projects');
	});

	it('resizes frames, reflows viewports, and imports external .flow.json files', () => {
		const base = createStarterFlowForStory({
			id: 'AUTH-02',
			slug: 'register-and-verify',
			title: 'Create an account and verify my email',
			domain: 'AUTH',
			routes: ['/(auth)/register'],
		});
		const fId = base.frames[0].id;
		const resized = resizeFrame(base, fId, 1280, 800);
		expect(resized.frames[0].width).toBe(1280);
		expect(resized.frames[0].height).toBe(800);

		const desktopPreview = applyViewportPreview(resized, 1280, 800, 'desktop');
		expect(desktopPreview.frames[0].width).toBe(1280);
		expect(desktopPreview.frames[1].x).toBe(1280 + 140);

		const externalRaw = JSON.stringify({
			version: 1,
			storyId: 'EXT-01',
			route: '/ext',
			sections: [],
			frames: [
				{
					id: 'ext-1',
					name: 'Imported screen',
					x: 0,
					y: 0,
					width: 390,
					height: 844,
					state: 'mobile',
					viewport: 'mobile',
					platform: 'web',
				},
			],
			edges: [],
		});
		const imported = importRawFlowIntoStory(externalRaw, 'AUTH-02', '/(auth)/register');
		expect(imported.errors).toEqual([]);
		expect(imported.doc?.storyId).toBe('AUTH-02');
		expect(imported.doc?.sections.length).toBe(1);
	});
});

describe('orthogonal flow arrow router', () => {
	it('routes right-to-left and bottom-to-top edges with rounded corners', () => {
		const a = { x: 0, y: 0, width: 390, height: 844 };
		const b = { x: 500, y: 0, width: 390, height: 844 };
		expect(inferBestSides(a, b)).toEqual({ fromSide: 'right', toSide: 'left' });
		expect(anchorPoint(a, 'right')).toEqual({ x: 390, y: 422 });

		const routed = routeFlowEdge(
			{
				id: 'e1',
				fromFrameId: 'a',
				toFrameId: 'b',
				fromSide: 'right',
				toSide: 'left',
				label: 'Next',
				kind: 'happy',
			},
			a,
			b,
		);
		expect(routed.path.startsWith('M ')).toBe(true);
		expect(routed.end).toEqual({ x: 500, y: 422 });
		expect(routed.arrowAngle).toBeCloseTo(0, 1);

		const curved = buildRoundedPolylinePath([
			{ x: 0, y: 0 },
			{ x: 100, y: 0 },
			{ x: 100, y: 100 },
		]);
		expect(curved).toContain('Q ');
	});

	it('validates frame crew IDs and routes UI-anchored tap-target hotspot arrows', () => {
		const doc = createStarterFlowForStory({
			id: 'BUILD-07',
			slug: 'publish-and-export',
			title: 'Publish, roll back, or take my code with me',
			domain: 'BUILD',
			routes: ['/(app)/projects/[id]'],
		});
		doc.frames[0].agents = ['koda', 'rena'];
		doc.edges[0].fromHotspot = { rx: 0.8, ry: 0.25, targetLabel: 'Publish' };
		expect(validateNomiFlow(JSON.stringify(doc))).toEqual([]);

		doc.edges[0].fromHotspot = { rx: 1.4, ry: -0.1 };
		expect(validateNomiFlow(JSON.stringify(doc)).some((e) => e.includes('fromHotspot'))).toBe(true);

		const a = { x: 0, y: 0, width: 1000, height: 800 };
		const b = { x: 1140, y: 0, width: 1000, height: 800 };
		const routed = routeFlowEdge(
			{
				id: 'e-hot',
				fromFrameId: 'a',
				toFrameId: 'b',
				fromSide: 'right',
				toSide: 'left',
				label: 'Publish live',
				kind: 'happy',
				fromHotspot: { rx: 0.8, ry: 0.25, targetLabel: 'Publish' },
			},
			a,
			b,
		);
		expect(routed.hasHotspot).toBe(true);
		expect(routed.start).toEqual({ x: 800, y: 200 });
		expect(routed.end).toEqual({ x: 1140, y: 400 });
	});
});
