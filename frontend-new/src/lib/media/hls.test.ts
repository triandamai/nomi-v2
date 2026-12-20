import { describe, expect, it, vi } from 'vitest';
import { attachStreamVideo, isHlsSource, isVideoSource } from './hls';

describe('streaming media detection', () => {
	it('recognizes HLS manifests with or without query strings', () => {
		expect(isHlsSource('https://assets.nomi.build/waitlist/launch/master.m3u8')).toBe(true);
		expect(isHlsSource('/waitlist/launch/master.m3u8')).toBe(true);
		expect(isHlsSource('https://assets.nomi.build/waitlist/launch/master.m3u8?v=2#frag')).toBe(true);
		expect(isHlsSource('https://assets.nomi.build/waitlist/launch.mp4')).toBe(false);
		expect(isHlsSource('')).toBe(false);
		expect(isHlsSource(null)).toBe(false);
	});

	it('recognizes streaming and progressive video extensions', () => {
		expect(isVideoSource('https://assets.nomi.build/waitlist/launch/master.m3u8')).toBe(true);
		expect(isVideoSource('https://assets.nomi.build/waitlist/launch.mp4')).toBe(true);
		expect(isVideoSource('https://assets.nomi.build/waitlist/launch.webm')).toBe(true);
		expect(isVideoSource('https://assets.nomi.build/waitlist/launch.mov?X-Amz-Expires=604800')).toBe(true);
		expect(isVideoSource('https://assets.nomi.build/waitlist/hero.webp')).toBe(false);
	});
});

describe('attachStreamVideo cleanup guard', () => {
	it('skips load() during cleanup when no src attribute was set on a progressive video', () => {
		const load = vi.fn();
		const pause = vi.fn();
		const el = {
			src: '',
			readyState: 0,
			getAttribute: () => '/waitlist/launch/demo.mp4',
			hasAttribute: () => false,
			removeAttribute: vi.fn(),
			load,
			pause,
			play: () => Promise.resolve(),
		} as unknown as HTMLVideoElement;

		const cleanup = attachStreamVideo(el, { src: '/waitlist/launch/demo.mp4', autoplay: false });
		cleanup();
		expect(pause).toHaveBeenCalledTimes(1);
		expect(load).not.toHaveBeenCalled();
	});
});
