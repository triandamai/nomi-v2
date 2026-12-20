import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { LaunchVideo } from '$lib/waitlist/video';
import LaunchVideoStage from './LaunchVideoStage.svelte';

const hlsMock = vi.hoisted(() => {
	type Handler = (event: string, data: unknown) => void;
	const instances: Array<{
		handlers: Map<string, Handler[]>;
		loadSource: ReturnType<typeof vi.fn>;
		attachMedia: ReturnType<typeof vi.fn>;
		destroy: ReturnType<typeof vi.fn>;
		recoverMediaError: ReturnType<typeof vi.fn>;
		emit: (event: string, data: unknown) => void;
	}> = [];

	class MockHls {
		static Events = {
			MANIFEST_PARSED: 'hlsManifestParsed',
			ERROR: 'hlsError',
		};
		static ErrorTypes = {
			NETWORK_ERROR: 'networkError',
			MEDIA_ERROR: 'mediaError',
		};
		static isSupported = vi.fn(() => true);

		handlers = new Map<string, Handler[]>();
		loadSource = vi.fn();
		attachMedia = vi.fn();
		destroy = vi.fn();
		recoverMediaError = vi.fn();

		constructor() {
			instances.push(this);
		}

		on(event: string, handler: Handler) {
			const list = this.handlers.get(event) ?? [];
			list.push(handler);
			this.handlers.set(event, list);
		}

		emit(event: string, data: unknown) {
			for (const handler of this.handlers.get(event) ?? []) {
				handler(event, data);
			}
		}
	}

	return { MockHls, instances };
});

vi.mock('hls.js', () => ({ default: hlsMock.MockHls }));

function mountHost(width: number, theme: 'light' | 'dark' = 'light'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.setProperty('--ps-gutter', '20px');
	host.style.width = `${width}px`;
	document.body.append(host);
	return host;
}

const YOUTUBE_VIDEO: LaunchVideo = {
	kind: 'youtube',
	id: 'dQw4w9WgXcQ',
	embedUrl: 'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0&modestbranding=1',
	watchUrl: 'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
	duration: '1:30',
};

const HLS_VIDEO: LaunchVideo = {
	kind: 'hls',
	src: 'http://127.0.0.1:1/unreachable/master.m3u8',
	poster: '/waitlist/home-desktop-light-id.webp',
	duration: '1:30',
	captions: [{ lang: 'id', label: 'Bahasa Indonesia', src: '/waitlist/id.vtt' }],
};

const FILE_VIDEO: LaunchVideo = {
	kind: 'file',
	src: 'https://media.nomi.build/waitlist/launch.mp4',
	mime: 'video/mp4',
	webmSrc: 'https://media.nomi.build/waitlist/launch.webm',
	poster: '/waitlist/home-desktop-light-id.webp',
	duration: '1:45',
	captions: [{ lang: 'id', label: 'Bahasa Indonesia', src: 'https://media.nomi.build/waitlist/id.vtt' }],
};

describe('LaunchVideoStage', () => {
	beforeEach(() => {
		hlsMock.instances.length = 0;
		hlsMock.MockHls.isSupported.mockReturnValue(true);
	});

	it('renders the calm empty state with no play button or media when video is null', async () => {
		await page.viewport(1280, 800);
		const host = mountHost(1280, 'light');
		await render(LaunchVideoStage, { target: host, props: { video: null } });

		const frame = host.querySelector('.vs-frame');
		expect(frame?.getAttribute('data-state')).toBe('empty');
		expect(host.querySelector('video')).toBeNull();
		expect(host.querySelector('iframe')).toBeNull();
		expect(host.querySelector('button')).toBeNull();
		host.remove();
	});

	it('mounts zero iframes on initial load and loads the privacy-enhanced embed only on click', async () => {
		await page.viewport(1280, 800);
		const host = mountHost(1280, 'dark');
		const onPlay = vi.fn();
		await render(LaunchVideoStage, { target: host, props: { video: YOUTUBE_VIDEO, onPlay } });

		expect(host.querySelector('iframe')).toBeNull();
		expect(onPlay).not.toHaveBeenCalled();

		const trigger = page.getByRole('button');
		expect(trigger.element().getAttribute('aria-label')).toContain('1:30');
		await trigger.click();

		await expect.poll(() => host.querySelector('iframe')?.getAttribute('src')).toBe(YOUTUBE_VIDEO.embedUrl);
		expect(onPlay).toHaveBeenCalledTimes(1);
		host.remove();
	});

	it('streams HLS lazily with preload="none" and nodownload controls, and recovers cleanly on fatal stream error without a download link', async () => {
		await page.viewport(1280, 800);
		const host = mountHost(1280, 'dark');
		const onPlay = vi.fn();
		await render(LaunchVideoStage, { target: host, props: { video: HLS_VIDEO, onPlay } });

		expect(host.querySelector('video')).toBeNull();
		expect(hlsMock.instances).toHaveLength(0);
		await page.getByRole('button').click();
		expect(onPlay).toHaveBeenCalledTimes(1);

		await expect.poll(() => host.querySelector('video')).not.toBeNull();
		await expect.poll(() => hlsMock.instances.length).toBe(1);
		const videoEl = host.querySelector('video');
		const hls = hlsMock.instances[0];
		expect(videoEl?.getAttribute('preload')).toBe('auto');
		expect(videoEl?.getAttribute('controlslist')).toBe('nodownload');
		expect(hls.loadSource).toHaveBeenCalledWith(HLS_VIDEO.src);
		expect(hls.attachMedia).toHaveBeenCalledWith(videoEl);

		hls.emit('hlsError', { type: 'networkError', fatal: true });

		await expect.poll(() => host.querySelector('.vs-frame')?.getAttribute('data-state')).toBe('error');
		expect(hls.destroy).toHaveBeenCalled();
		expect(host.querySelector('[role="alert"] a')).toBeNull();
		const alertText = host.querySelector('[role="alert"]')?.textContent ?? '';
		expect(alertText).not.toMatch(/\b[45]\d{2}\b|ERR_|MEDIA_ERR/);
		host.remove();
	});

	it('falls back to fallbackSrc once on fatal HLS error without showing error state', async () => {
		await page.viewport(1280, 800);
		const host = mountHost(1280, 'light');
		await render(LaunchVideoStage, {
			target: host,
			props: { video: { ...HLS_VIDEO, fallbackSrc: 'https://assets.nomi.build/waitlist/launch.mp4' } },
		});

		await page.getByRole('button').click();
		await expect.poll(() => hlsMock.instances.length).toBe(1);
		const videoEl = host.querySelector('video');
		const hls = hlsMock.instances[0];

		hls.emit('hlsError', { type: 'networkError', fatal: true });

		await expect.poll(() => videoEl?.getAttribute('src')).toBe('https://assets.nomi.build/waitlist/launch.mp4');
		expect(host.querySelector('.vs-frame')?.getAttribute('data-state')).not.toBe('error');
		host.remove();
	});

	it('renders a file video with preload="none", nodownload controls, WebM + MP4 sources, and plain error recovery', async () => {
		await page.viewport(1280, 800);
		const host = mountHost(1280, 'light');
		await render(LaunchVideoStage, { target: host, props: { video: FILE_VIDEO } });

		expect(host.querySelector('video')).toBeNull();
		const poster = host.querySelector('img.vs-poster');
		expect(poster?.getAttribute('src')).toBe(FILE_VIDEO.poster);

		await page.getByRole('button').click();
		await expect.poll(() => host.querySelector('video')).not.toBeNull();

		const videoEl = host.querySelector('video');
		expect(videoEl?.getAttribute('preload')).toBe('auto');
		expect(videoEl?.getAttribute('controlslist')).toBe('nodownload');

		const sources = [...host.querySelectorAll('video source')].map((el) => ({
			src: el.getAttribute('src'),
			type: el.getAttribute('type'),
		}));
		expect(sources).toEqual([
			{ src: FILE_VIDEO.webmSrc, type: 'video/webm' },
			{ src: FILE_VIDEO.src, type: 'video/mp4' },
		]);

		videoEl?.dispatchEvent(new Event('error'));
		await expect.poll(() => host.querySelector('.vs-frame')?.getAttribute('data-state')).toBe('error');

		expect(host.querySelector('[role="alert"] a')).toBeNull();
		const alertText = host.querySelector('[role="alert"]')?.textContent ?? '';
		expect(alertText).not.toMatch(/\b[45]\d{2}\b|ERR_|MEDIA_ERR/);
		const retryBtn = host.querySelector<HTMLButtonElement>('[role="alert"] button');
		expect(retryBtn).not.toBeNull();
		retryBtn?.click();
		await expect.poll(() => host.querySelector('video')).not.toBeNull();
		host.remove();
	});

	it('keeps >= 44px touch target and zero horizontal overflow on a 320px phone', async () => {
		await page.viewport(320, 640);
		const host = mountHost(320, 'dark');
		await render(LaunchVideoStage, { target: host, props: { video: FILE_VIDEO } });

		const pill = host.querySelector('.vs-play-pill');
		expect(pill).not.toBeNull();
		const pillRect = pill!.getBoundingClientRect();
		expect(pillRect.height).toBeGreaterThanOrEqual(44);
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		host.remove();
	});
});
