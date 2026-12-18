import { describe, expect, it } from 'vitest';
import { isHlsSource, isVideoSource } from './hls';

describe('streaming media detection', () => {
	it('recognizes HLS manifests with or without query strings', () => {
		expect(isHlsSource('https://assets.nomi.build/waitlist/launch/master.m3u8')).toBe(true);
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
