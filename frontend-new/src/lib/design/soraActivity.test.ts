import type { ChatEvent } from '$lib/chat/events';
import type { DesignDrawingEvent, PenElement } from './liveDrawing';
import { describe, expect, it } from 'vitest';
import { applyChatEventToSora, createSoraTracker, extractStreamTarget } from './soraActivity';

describe('soraActivity', () => {
	it('activates Sora on AgentSessionStarted and tracks streaming save_preview elements', () => {
		let tracker = createSoraTracker();
		tracker = applyChatEventToSora(tracker, {
			kind: 'AgentSessionStarted',
			agent_session_id: 'a1',
			agent_type: 'design',
			agent_display_name: 'Sora',
		});
		expect(tracker.state.active).toBe(true);

		tracker = applyChatEventToSora(tracker, {
			kind: 'Delta',
			turn_job_id: 'j1',
			event: { block: { ToolUse: { name: 'save_preview' } } },
		});
		expect(tracker.state.tool).toBe('save_preview');
		expect(tracker.state.label).toBe('Drawing canvas…');

		tracker = applyChatEventToSora(tracker, {
			kind: 'Delta',
			turn_job_id: 'j1',
			event: { ToolInputDelta: { partial_json: '{"files":[{"path":"canvas.pen","content":"{\\"id\\":\\"hero-section\\"}"}]}' } },
		});
		expect(tracker.state.targetId).toBe('hero-section');
		expect(tracker.state.label).toBe('Drawing hero-section');

		tracker = applyChatEventToSora(tracker, { kind: 'TurnCompleted', turn_job_id: 'j1', message_id: 'm1' });
		expect(tracker.state.active).toBe(false);
		expect(tracker.shouldRefresh).toBe(true);
	});

	it('follows the element Sora is drawing and says what it is', () => {
		const part = (step: number, path: number[], node: PenElement): DesignDrawingEvent => ({
			kind: 'DesignDrawing',
			version: 1,
			direction_id: 'editorial',
			screen_id: 'design-1',
			step,
			parts: [{ path, node }],
		});
		let tracker = applyChatEventToSora(createSoraTracker(), part(1, [], { id: 'design-1', type: 'frame', children: [] }));
		expect(tracker.state.active).toBe(true);
		expect(tracker.shouldRefresh).toBe(false);

		tracker = applyChatEventToSora(tracker, part(2, [0], { id: 'd1-headline', type: 'text', content: 'Kopi pagi, siap diambil sebelum kereta datang' }));
		expect(tracker.state).toMatchObject({ targetId: 'd1-headline', label: 'Writing “Kopi pagi, siap diambil sebelum…”' });
		tracker = applyChatEventToSora(tracker, part(3, [1], { id: 'd1-photo', type: 'rectangle', fill: { type: 'image', src: '_images/kopi.jpg' } }));
		expect(tracker.state.label).toBe('Placing a photo');
		tracker = applyChatEventToSora(tracker, part(4, [2], { id: 'd1-menu', type: 'frame', name: 'Menu' }));
		expect(tracker.state.label).toBe('Drawing Menu');
		tracker = applyChatEventToSora(tracker, { kind: 'DesignChanged', tool: 'generate_visual_directions' });
		expect(tracker.state.drawing?.artboards['design-1'].frame.children).toHaveLength(3);
	});

	it('keeps what is drawn when the crew reports its phase again', () => {
		const opened: DesignDrawingEvent = {
			kind: 'DesignDrawing',
			version: 1,
			direction_id: 'editorial',
			screen_id: 'design-1',
			step: 1,
			parts: [{ path: [], node: { id: 'design-1', type: 'frame', children: [] } }],
		};
		const drawn = applyChatEventToSora(createSoraTracker(), opened);
		const later = applyChatEventToSora(drawn, {
			kind: 'AgentPhaseChanged',
			agent_display_name: 'Sora',
			phase: 'running_tool',
			detail: 'generate_visual_directions',
		} as ChatEvent);
		expect(later.state.drawing?.artboards['design-1']).toBeDefined();
	});

	it('tracks screenshot_preview inspection target without forcing a refresh', () => {
		let tracker = createSoraTracker();
		tracker = applyChatEventToSora(tracker, {
			kind: 'AgentPhaseChanged',
			agent_session_id: 'a1',
			phase: 'calling_tool',
			detail: 'screenshot_preview',
			agent_display_name: 'Sora',
		});
		expect(tracker.state.active).toBe(true);
		expect(tracker.state.label).toBe('Inspecting preview…');

		tracker = applyChatEventToSora(tracker, {
			kind: 'Delta',
			turn_job_id: 'j1',
			event: { ToolInputDelta: { partial_json: '{"target":"menu-phone"}' } },
		});
		expect(tracker.state.targetId).toBe('menu-phone');
		expect(tracker.state.label).toBe('Inspecting menu-phone');

		tracker = applyChatEventToSora(tracker, { kind: 'TurnCompleted', turn_job_id: 'j1', message_id: 'm2' });
		expect(tracker.state.active).toBe(false);
		expect(tracker.shouldRefresh).toBe(false);
	});

	it('ignores target "all" for screenshot_preview', () => {
		expect(extractStreamTarget('screenshot_preview', '{"target":"all"}')).toBeNull();
		expect(extractStreamTarget('screenshot_preview', '{"target":"nav-bar"}')).toBe('nav-bar');
	});

	it('parses externally-tagged ContentBlockStart.block.ToolUse for patch_preview and refreshes mid-turn on DesignChanged', () => {
		let tracker = createSoraTracker();
		tracker = applyChatEventToSora(tracker, {
			kind: 'Delta',
			turn_job_id: 'j2',
			event: { ContentBlockStart: { index: 0, block: { ToolUse: { id: 't1', name: 'patch_preview' } } } },
		});
		expect(tracker.state.active).toBe(true);
		expect(tracker.state.tool).toBe('patch_preview');
		expect(tracker.state.label).toBe('Updating canvas…');

		tracker = applyChatEventToSora(tracker, {
			kind: 'Delta',
			turn_job_id: 'j2',
			event: { ToolInputDelta: { partial_json: '{"operations":[{"op":"insert","node":{"id":"pricing-card"}}]}' } },
		});
		expect(tracker.state.targetId).toBe('pricing-card');
		expect(tracker.state.label).toBe('Updating pricing-card');

		tracker = applyChatEventToSora(tracker, { kind: 'DesignChanged', tool: 'patch_preview' });
		expect(tracker.shouldRefresh).toBe(true);
		expect(tracker.state.active).toBe(true);
	});

	it('follows Sora drawing three directions and refreshes when the turn ends', () => {
		let tracker = applyChatEventToSora(createSoraTracker(), {
			kind: 'Delta',
			turn_job_id: 'j3',
			event: { ContentBlockStart: { index: 0, block: { ToolUse: { id: 't1', name: 'generate_visual_directions' } } } },
		});
		expect(tracker.state.active).toBe(true);
		expect(tracker.state.tool).toBe('generate_visual_directions');
		expect(tracker.state.label).toBe('Drawing directions…');

		tracker = applyChatEventToSora(tracker, { kind: 'TurnCompleted', turn_job_id: 'j3', message_id: 'm3' });
		expect(tracker.shouldRefresh).toBe(true);
	});

	it('shows Sora making an image, which leaves the canvas as it is', () => {
		let tracker = applyChatEventToSora(createSoraTracker(), {
			kind: 'AgentPhaseChanged',
			agent_session_id: 'a1',
			phase: 'calling_tool',
			detail: 'generate_image',
			agent_display_name: 'Sora',
		});
		expect(tracker.state.label).toBe('Making an image…');

		tracker = applyChatEventToSora(tracker, { kind: 'TurnCompleted', turn_job_id: 'j4', message_id: 'm4' });
		expect(tracker.shouldRefresh).toBe(false);
	});
});
