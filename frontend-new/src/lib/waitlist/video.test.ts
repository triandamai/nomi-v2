import { describe, expect, it } from 'vitest';
import { launchVideoFromEnv, parseLaunchVideo, resolveLaunchVideo, resolvePublicAssetUrl } from './video';

describe('parseLaunchVideo', () => {
	it('parses an HLS .m3u8 stream on Cloudflare R2 with optional MP4 fallback, poster, duration, and captions', () => {
		const video = parseLaunchVideo({
			url: 'https://media.nomi.build/waitlist/launch/master.m3u8',
			fallbackUrl: 'https://media.nomi.build/waitlist/launch-2027.mp4',
			posterUrl: 'https://media.nomi.build/waitlist/launch-2027-poster.webp',
			duration: '1:30',
			captionIdUrl: 'https://media.nomi.build/waitlist/launch-2027-id.vtt',
			captionEnUrl: 'https://media.nomi.build/waitlist/launch-2027-en.vtt',
		});

		expect(video).toEqual({
			kind: 'hls',
			src: 'https://media.nomi.build/waitlist/launch/master.m3u8',
			fallbackSrc: 'https://media.nomi.build/waitlist/launch-2027.mp4',
			poster: 'https://media.nomi.build/waitlist/launch-2027-poster.webp',
			duration: '1:30',
			captions: [
				{ lang: 'id', label: 'Bahasa Indonesia', src: 'https://media.nomi.build/waitlist/launch-2027-id.vtt' },
				{ lang: 'en', label: 'English', src: 'https://media.nomi.build/waitlist/launch-2027-en.vtt' },
			],
		});
	});

	it('parses Cloudflare Stream HLS manifests and local .m3u8 streams as HLS', () => {
		expect(parseLaunchVideo({ url: 'https://customer-abc123.cloudflarestream.com/deadbeef12345678/manifest/video.m3u8' })).toEqual({
			kind: 'hls',
			src: 'https://customer-abc123.cloudflarestream.com/deadbeef12345678/manifest/video.m3u8',
			captions: [],
		});

		expect(parseLaunchVideo({ url: 'http://127.0.0.1:4191/hls/master.m3u8' })).toEqual({
			kind: 'hls',
			src: 'http://127.0.0.1:4191/hls/master.m3u8',
			captions: [],
		});
	});

	it('parses an R2 MP4 URL with optional WebM, poster, duration, and captions without exposing a raw download watchUrl', () => {
		const video = parseLaunchVideo({
			url: 'https://media.nomi.build/waitlist/launch-2027.mp4',
			webmUrl: 'https://media.nomi.build/waitlist/launch-2027.webm',
			posterUrl: 'https://media.nomi.build/waitlist/launch-2027-poster.webp',
			duration: '1:30',
			captionIdUrl: 'https://media.nomi.build/waitlist/launch-2027-id.vtt',
			captionEnUrl: 'https://media.nomi.build/waitlist/launch-2027-en.vtt',
		});

		expect(video).toEqual({
			kind: 'file',
			src: 'https://media.nomi.build/waitlist/launch-2027.mp4',
			mime: 'video/mp4',
			webmSrc: 'https://media.nomi.build/waitlist/launch-2027.webm',
			poster: 'https://media.nomi.build/waitlist/launch-2027-poster.webp',
			duration: '1:30',
			captions: [
				{ lang: 'id', label: 'Bahasa Indonesia', src: 'https://media.nomi.build/waitlist/launch-2027-id.vtt' },
				{ lang: 'en', label: 'English', src: 'https://media.nomi.build/waitlist/launch-2027-en.vtt' },
			],
		});
	});

	it('accepts root-relative and localhost video files for local testing', () => {
		expect(parseLaunchVideo({ url: '/waitlist/launch.mp4', posterUrl: '/waitlist/poster.webp' })).toEqual({
			kind: 'file',
			src: '/waitlist/launch.mp4',
			mime: 'video/mp4',
			poster: '/waitlist/poster.webp',
			captions: [],
		});

		expect(parseLaunchVideo({ url: 'http://127.0.0.1:4180/waitlist/launch.webm' })).toEqual({
			kind: 'file',
			src: 'http://127.0.0.1:4180/waitlist/launch.webm',
			mime: 'video/webm',
			captions: [],
		});
	});

	it('converts YouTube watch, short, and youtu.be URLs into privacy-enhanced embeds', () => {
		for (const url of [
			'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
			'https://youtu.be/dQw4w9WgXcQ',
			'https://www.youtube.com/shorts/dQw4w9WgXcQ',
			'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ',
		]) {
			expect(parseLaunchVideo({ url, duration: '2:05' })).toEqual({
				kind: 'youtube',
				id: 'dQw4w9WgXcQ',
				embedUrl: 'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0&modestbranding=1',
				watchUrl: 'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
				duration: '2:05',
			});
		}
	});

	it('parses Cloudflare Stream iframe and Vimeo URLs into iframe embeds', () => {
		expect(parseLaunchVideo({ url: 'https://customer-abc123.cloudflarestream.com/deadbeef12345678/iframe' })).toEqual({
			kind: 'iframe',
			embedUrl: 'https://customer-abc123.cloudflarestream.com/deadbeef12345678/iframe?autoplay=true',
			watchUrl: 'https://customer-abc123.cloudflarestream.com/deadbeef12345678/iframe',
		});

		expect(parseLaunchVideo({ url: 'https://vimeo.com/123456789' })).toEqual({
			kind: 'iframe',
			embedUrl: 'https://player.vimeo.com/video/123456789?autoplay=1&dnt=1',
			watchUrl: 'https://vimeo.com/123456789',
		});
	});

	it('rejects empty, non-HTTPS remote, protocol-relative, and untrusted URLs', () => {
		expect(parseLaunchVideo({ url: '' })).toBeNull();
		expect(parseLaunchVideo({ url: 'javascript:alert(1)' })).toBeNull();
		expect(parseLaunchVideo({ url: '//evil.example/launch.m3u8' })).toBeNull();
		expect(parseLaunchVideo({ url: 'http://media.nomi.build/launch.m3u8' })).toBeNull();
		expect(parseLaunchVideo({ url: 'http://media.nomi.build/launch.mp4' })).toBeNull();
		expect(parseLaunchVideo({ url: 'https://example.com/not-a-video' })).toBeNull();
		expect(parseLaunchVideo({ url: 'https://media.nomi.build/launch.mov' })).toBeNull();
	});

	it('ignores unsafe optional fallback, poster, webm, caption, and overly long duration values', () => {
		const video = parseLaunchVideo({
			url: 'https://media.nomi.build/waitlist/launch/master.m3u8',
			fallbackUrl: 'javascript:alert(1)',
			posterUrl: 'http://insecure.example/poster.webp',
			duration: 'not-a-valid-duration-string-at-all',
			captionIdUrl: '//evil.example/id.vtt',
		});

		expect(video).toEqual({
			kind: 'hls',
			src: 'https://media.nomi.build/waitlist/launch/master.m3u8',
			captions: [],
		});
	});
});

describe('launchVideoFromEnv', () => {
	it('hides the stage when neither URL nor stage flag is set', () => {
		expect(launchVideoFromEnv({})).toEqual({ video: null, showStage: false });
	});

	it('enables the empty staging stage when PUBLIC_WAITLIST_VIDEO_STAGE=1 is set without a URL', () => {
		expect(launchVideoFromEnv({ PUBLIC_WAITLIST_VIDEO_STAGE: '1' })).toEqual({ video: null, showStage: true });
	});

	it('shows the HLS streaming stage when PUBLIC_WAITLIST_VIDEO_URL points to an .m3u8 manifest', () => {
		const resolved = launchVideoFromEnv({
			PUBLIC_WAITLIST_VIDEO_URL: 'https://media.nomi.build/waitlist/launch/master.m3u8',
			PUBLIC_WAITLIST_VIDEO_FALLBACK_URL: 'https://media.nomi.build/waitlist/launch.mp4',
			PUBLIC_WAITLIST_VIDEO_DURATION: '1:45',
		});
		expect(resolved.showStage).toBe(true);
		expect(resolved.video?.kind).toBe('hls');
		expect(resolved.video?.duration).toBe('1:45');
	});
});

describe('resolveLaunchVideo', () => {
	it('falls back to a streaming HLS video configured in Admin heroAssetUrl and rewrites public assets host to same-origin /public/assets/', () => {
		const resolved = resolveLaunchVideo({}, 'https://assets.nomi.build/waitlist/launch/master.m3u8');
		expect(resolved.showStage).toBe(true);
		expect(resolved.fromHeroAsset).toBe(true);
		expect(resolved.video).toEqual({
			kind: 'hls',
			src: '/public/assets/waitlist/launch/master.m3u8',
			poster: '/waitlist/launch-poster.webp',
			captions: [],
		});
	});

	it('rewrites assets.nomi.build, assets-staging.nomi.build, and custom PUBLIC_ASSETS_HOST URLs to /public/assets/', () => {
		expect(resolvePublicAssetUrl('https://assets.nomi.build/waitlist/demo.mp4')).toBe('/public/assets/waitlist/demo.mp4');
		expect(resolvePublicAssetUrl('https://assets-staging.nomi.build/waitlist/demo.mp4')).toBe('/public/assets/waitlist/demo.mp4');
		expect(resolvePublicAssetUrl('https://cdn.example.test/videos/intro.mp4', 'cdn.example.test')).toBe('/public/assets/videos/intro.mp4');
		expect(resolvePublicAssetUrl('https://media.other.com/launch.mp4')).toBe('https://media.other.com/launch.mp4');
		expect(resolvePublicAssetUrl('/public/assets/waitlist/demo.mp4')).toBe('/public/assets/waitlist/demo.mp4');
	});

	it('prefers a video in Admin heroAssetUrl over PUBLIC_WAITLIST_VIDEO_URL without inheriting env duration or fallbackUrl', () => {
		const resolved = resolveLaunchVideo(
			{
				PUBLIC_WAITLIST_VIDEO_URL: '/waitlist/launch/master.m3u8',
				PUBLIC_WAITLIST_VIDEO_FALLBACK_URL: '/waitlist/launch-fallback.mp4',
				PUBLIC_WAITLIST_VIDEO_DURATION: '1:21',
			},
			'https://assets.nomi.build/waitlist/other.mp4',
		);
		expect(resolved.showStage).toBe(true);
		expect(resolved.fromHeroAsset).toBe(true);
		expect(resolved.video).toEqual({
			kind: 'file',
			src: '/public/assets/waitlist/other.mp4',
			mime: 'video/mp4',
			poster: '/waitlist/launch-poster.webp',
			captions: [],
		});
	});

	it('falls back to PUBLIC_WAITLIST_VIDEO_URL when heroAssetUrl is empty or a non-video image', () => {
		const env = {
			PUBLIC_WAITLIST_VIDEO_URL: '/waitlist/launch/master.m3u8',
			PUBLIC_WAITLIST_VIDEO_DURATION: '1:21',
		};
		for (const heroAsset of [undefined, '', 'https://assets.nomi.build/waitlist/hero.webp']) {
			const resolved = resolveLaunchVideo(env, heroAsset);
			expect(resolved.showStage).toBe(true);
			expect(resolved.fromHeroAsset).toBeUndefined();
			expect(resolved.video?.kind).toBe('hls');
			expect(resolved.video && 'src' in resolved.video ? resolved.video.src : '').toBe('/waitlist/launch/master.m3u8');
			expect(resolved.video?.duration).toBe('1:21');
		}
	});
});
