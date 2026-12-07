import { describe, expect, it } from 'vitest';
import { formatDurationLabel, formatTimecode, latestVideo, videoMeta, videoSrc } from './video';
import type { StudioPreview } from './designStudio';

describe('video composition helpers', () => {
	it('parses composition dimensions, duration, and fps with clean defaults', () => {
		const meta = videoMeta('<div data-composition-id="reel" data-width="1080" data-height="1920" data-duration="12.5" data-fps="60"></div>');
		expect(meta).toEqual({ width: 1080, height: 1920, duration: 12.5, fps: 60 });
		expect(videoMeta('<div>fallback</div>')).toEqual({ width: 1280, height: 720, duration: 5, fps: 30 });
	});

	it('picks the newest video version and builds sandboxed preview URLs', () => {
		const previews = [
			{ version: 1, kind: 'design' },
			{ version: 2, kind: 'video', preview_token: 'v2' },
			{ version: 4, kind: 'video', preview_token: 'v4' },
			{ version: 3, kind: 'video', preview_token: 'v3' },
		] as unknown as StudioPreview[];
		expect(latestVideo(previews)?.version).toBe(4);
		expect(latestVideo([])).toBeNull();
		expect(videoSrc('tk 1')).toBe('/design-preview/tk%201/index.html');
	});

	it('formats durations and millisecond timecodes cleanly', () => {
		expect(formatDurationLabel(5)).toBe('5s');
		expect(formatDurationLabel(12.5)).toBe('12.5s');
		expect(formatDurationLabel(75)).toBe('1:15');
		expect(formatTimecode(0)).toBe('00:00.0');
		expect(formatTimecode(62340)).toBe('01:02.3');
	});
});
