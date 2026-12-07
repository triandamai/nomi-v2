import { describe, expect, it } from 'vitest';
import { clock, latestVideo, readVideoState, sceneLength, videoLength, videoOutline, videoSpec, videoSrc } from './video';
import type { StudioPreview } from './designStudio';

const html = `<!doctype html><html><body>
<div id="root" data-composition-id="main" data-start="0" data-width="1920" data-height="1080" data-duration="12" data-fps="30">
  <div id="intro" data-composition-id="intro" data-composition-src="compositions/intro.html" data-start="0" data-duration="3"></div>
  <div id="the-stall" data-composition-id="the-stall" data-composition-src="compositions/the-stall.html" data-start="intro + 0" data-duration="4" data-notes="Steam &amp; the queue."></div>
  <div id="order" data-composition-id="order" data-name="Pre-order" data-composition-src="compositions/order.html" data-start="7" data-duration="5"></div>
  <audio id="music" data-start="0" data-volume="0.6" src="assets/music.mp3"></audio>
</div></body></html>`;

describe('a video Sora made', () => {
	it('reads its scenes from the root page: when each starts, how long it runs, its name and notes', () => {
		expect(videoOutline(html)).toEqual({
			duration: 12000,
			width: 1920,
			height: 1080,
			fps: 30,
			scenes: [
				{ id: 'intro', name: 'Intro', start: 0, duration: 3000, notes: '' },
				{ id: 'the-stall', name: 'The stall', start: 3000, duration: 4000, notes: 'Steam & the queue.' },
				{ id: 'order', name: 'Pre-order', start: 7000, duration: 5000, notes: '' },
			],
		});
	});

	it('is still a video without scene files, and nothing without a root', () => {
		expect(videoOutline('<div data-composition-id="main" data-duration="4"></div>')).toEqual({ duration: 4000, width: 1920, height: 1080, fps: 30, scenes: [] });
		expect(videoOutline('<html><body>hi</body></html>')).toBeNull();
	});

	it('is the chat’s newest video version', () => {
		const preview = (version: number, kind?: StudioPreview['kind']) => ({ version, kind, preview_token: `t${version}` }) as StudioPreview;
		expect(latestVideo([preview(1, 'video'), preview(3, 'deck'), preview(2, 'video')])?.version).toBe(2);
		expect(latestVideo([preview(1, 'deck')])).toBeNull();
		expect(videoSrc('a b')).toBe('/design-preview/a%20b/index.html');
	});

	it('reads what the video runtime reports, and nothing else', () => {
		const state = { type: 'nomi-video-state', time: 7000, duration: 12000, playing: true, scene: 'order', scenes: [{ id: 'order', name: 'Pre-order', start: 7000, duration: 5000, notes: '' }], width: 1080, height: 1920, fps: 30 };
		expect(readVideoState(state)).toEqual({ time: 7000, duration: 12000, playing: true, scene: 'order', scenes: state.scenes, width: 1080, height: 1920, fps: 30 });
		expect(readVideoState({ ...state, type: 'preview-goto' })).toBeNull();
		expect(readVideoState({ ...state, time: 'soon' })).toBeNull();
		expect(readVideoState(null)).toBeNull();
		expect(readVideoState({ ...state, scenes: [{ id: 1 }] })?.scenes).toEqual([]);
	});

	it('says times the way the player does', () => {
		expect([clock(0), clock(7400), clock(65_000)]).toEqual(['00:00', '00:07', '01:05']);
		expect([videoLength(12_000), videoLength(75_500)]).toEqual(['0:12', '1:16']);
		expect([sceneLength(5000), sceneLength(2500), sceneLength(400)]).toEqual(['5s', '2.5s', '0.4s']);
		expect([videoSpec(1920, 1080, 30), videoSpec(1080, 1920, 24), videoSpec(1280, 720, 60)]).toEqual(['1080p · 30 fps', '1080p · 24 fps', '720p · 60 fps']);
	});
});
