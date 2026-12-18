export type LaunchVideoCaption = {
	lang: 'id' | 'en';
	label: string;
	src: string;
};

export type LaunchVideo =
	| {
			kind: 'hls';
			src: string;
			fallbackSrc?: string;
			poster?: string;
			duration?: string;
			captions: LaunchVideoCaption[];
			watchUrl?: string;
	  }
	| {
			kind: 'file';
			src: string;
			mime: 'video/mp4' | 'video/webm';
			webmSrc?: string;
			poster?: string;
			duration?: string;
			captions: LaunchVideoCaption[];
			watchUrl?: string;
	  }
	| {
			kind: 'youtube';
			id: string;
			embedUrl: string;
			watchUrl: string;
			poster?: string;
			duration?: string;
	  }
	| {
			kind: 'iframe';
			embedUrl: string;
			watchUrl: string;
			poster?: string;
			duration?: string;
	  };

export type LaunchVideoInput = {
	url?: string;
	webmUrl?: string;
	fallbackUrl?: string;
	posterUrl?: string;
	duration?: string;
	captionIdUrl?: string;
	captionEnUrl?: string;
};

export type LaunchVideoConfig = {
	video: LaunchVideo | null;
	showStage: boolean;
	fromHeroAsset?: boolean;
};

const YOUTUBE_ID = /^[A-Za-z0-9_-]{11}$/;
const VIMEO_ID = /^\d{4,16}$/;
const DURATION_PATTERN = /^\d{1,2}:\d{2}(?::\d{2})?$/;
const LOCAL_HOSTS = new Set(['localhost', '127.0.0.1']);

function isRootRelative(raw: string): boolean {
	return raw.startsWith('/') && !raw.startsWith('//');
}

function parseSafeUrl(raw: string | undefined, allowLocalHttp: boolean): { raw: string; parsed: URL | null } | null {
	const trimmed = (raw ?? '').trim();
	if (!trimmed) return null;
	if (isRootRelative(trimmed)) return { raw: trimmed, parsed: null };
	let parsed: URL;
	try {
		parsed = new URL(trimmed);
	} catch {
		return null;
	}
	if (parsed.protocol === 'https:') return { raw: trimmed, parsed };
	if (allowLocalHttp && parsed.protocol === 'http:' && LOCAL_HOSTS.has(parsed.hostname)) {
		return { raw: trimmed, parsed };
	}
	return null;
}

function cleanPath(path: string): string {
	return path.split('?')[0].split('#')[0].toLowerCase();
}

function isHlsPath(path: string): boolean {
	return cleanPath(path).endsWith('.m3u8');
}

function videoMime(path: string): 'video/mp4' | 'video/webm' | null {
	const clean = cleanPath(path);
	if (clean.endsWith('.mp4')) return 'video/mp4';
	if (clean.endsWith('.webm')) return 'video/webm';
	return null;
}

function safePoster(raw: string | undefined): string | undefined {
	const asset = parseSafeUrl(raw, true);
	return asset ? asset.raw : undefined;
}

function safeDuration(raw: string | undefined): string | undefined {
	const trimmed = (raw ?? '').trim();
	return DURATION_PATTERN.test(trimmed) ? trimmed : undefined;
}

function safeCaption(raw: string | undefined): string | undefined {
	const asset = parseSafeUrl(raw, true);
	if (!asset) return undefined;
	const pathname = asset.parsed ? asset.parsed.pathname : asset.raw;
	return cleanPath(pathname).endsWith('.vtt') ? asset.raw : undefined;
}

function buildCaptions(captionIdUrl?: string, captionEnUrl?: string): LaunchVideoCaption[] {
	const captions: LaunchVideoCaption[] = [];
	const idCaption = safeCaption(captionIdUrl);
	const enCaption = safeCaption(captionEnUrl);
	if (idCaption) captions.push({ lang: 'id', label: 'Bahasa Indonesia', src: idCaption });
	if (enCaption) captions.push({ lang: 'en', label: 'English', src: enCaption });
	return captions;
}

function youtubeIdFrom(url: URL): string | null {
	const host = url.hostname.toLowerCase();
	if (host === 'youtu.be') {
		const id = url.pathname.replace(/^\/+/, '').split('/')[0];
		return YOUTUBE_ID.test(id) ? id : null;
	}
	if (host === 'youtube.com' || host === 'www.youtube.com' || host === 'm.youtube.com' || host === 'www.youtube-nocookie.com' || host === 'youtube-nocookie.com') {
		if (url.pathname === '/watch') {
			const id = url.searchParams.get('v') ?? '';
			return YOUTUBE_ID.test(id) ? id : null;
		}
		const match = url.pathname.match(/^\/(?:embed|shorts)\/([A-Za-z0-9_-]{11})(?:\/|$)/);
		return match ? match[1] : null;
	}
	return null;
}

function vimeoIdFrom(url: URL): string | null {
	const host = url.hostname.toLowerCase();
	if (host === 'vimeo.com' || host === 'www.vimeo.com') {
		const id = url.pathname.replace(/^\/+/, '').split('/')[0];
		return VIMEO_ID.test(id) ? id : null;
	}
	if (host === 'player.vimeo.com') {
		const match = url.pathname.match(/^\/video\/(\d{4,16})(?:\/|$)/);
		return match ? match[1] : null;
	}
	return null;
}

function isCloudflareStream(url: URL): boolean {
	const host = url.hostname.toLowerCase();
	return host === 'iframe.videodelivery.net' || host.endsWith('.cloudflarestream.com');
}

export function parseLaunchVideo(input: LaunchVideoInput): LaunchVideo | null {
	const source = parseSafeUrl(input.url, true);
	if (!source) return null;

	const poster = safePoster(input.posterUrl);
	const duration = safeDuration(input.duration);
	const pathname = source.parsed ? source.parsed.pathname : source.raw;

	if (isHlsPath(pathname)) {
		const fallbackCandidate = parseSafeUrl(input.fallbackUrl, true);
		const fallbackPath = fallbackCandidate ? (fallbackCandidate.parsed ? fallbackCandidate.parsed.pathname : fallbackCandidate.raw) : '';
		const fallbackSrc = fallbackCandidate && videoMime(fallbackPath) ? fallbackCandidate.raw : undefined;
		return {
			kind: 'hls',
			src: source.raw,
			...(fallbackSrc ? { fallbackSrc } : {}),
			...(poster ? { poster } : {}),
			...(duration ? { duration } : {}),
			captions: buildCaptions(input.captionIdUrl, input.captionEnUrl),
		};
	}

	const mime = videoMime(pathname);

	if (mime) {
		const webmCandidate = parseSafeUrl(input.webmUrl, true);
		const webmPath = webmCandidate ? (webmCandidate.parsed ? webmCandidate.parsed.pathname : webmCandidate.raw) : '';
		const webmSrc = mime === 'video/mp4' && webmCandidate && videoMime(webmPath) === 'video/webm' ? webmCandidate.raw : undefined;

		return {
			kind: 'file',
			src: source.raw,
			mime,
			...(webmSrc ? { webmSrc } : {}),
			...(poster ? { poster } : {}),
			...(duration ? { duration } : {}),
			captions: buildCaptions(input.captionIdUrl, input.captionEnUrl),
		};
	}

	if (!source.parsed || source.parsed.protocol !== 'https:') return null;

	const youtubeId = youtubeIdFrom(source.parsed);
	if (youtubeId) {
		return {
			kind: 'youtube',
			id: youtubeId,
			embedUrl: `https://www.youtube-nocookie.com/embed/${youtubeId}?autoplay=1&rel=0&modestbranding=1`,
			watchUrl: `https://www.youtube.com/watch?v=${youtubeId}`,
			...(poster ? { poster } : {}),
			...(duration ? { duration } : {}),
		};
	}

	const vimeoId = vimeoIdFrom(source.parsed);
	if (vimeoId) {
		return {
			kind: 'iframe',
			embedUrl: `https://player.vimeo.com/video/${vimeoId}?autoplay=1&dnt=1`,
			watchUrl: `https://vimeo.com/${vimeoId}`,
			...(poster ? { poster } : {}),
			...(duration ? { duration } : {}),
		};
	}

	if (isCloudflareStream(source.parsed)) {
		const embed = new URL(source.parsed.toString());
		embed.searchParams.set('autoplay', 'true');
		return {
			kind: 'iframe',
			embedUrl: embed.toString(),
			watchUrl: source.raw,
			...(poster ? { poster } : {}),
			...(duration ? { duration } : {}),
		};
	}

	return null;
}

function isTruthyFlag(raw: string | undefined): boolean {
	const value = (raw ?? '').trim().toLowerCase();
	return value === '1' || value === 'true';
}

export function launchVideoFromEnv(env: Record<string, string | undefined>): LaunchVideoConfig {
	const video = parseLaunchVideo({
		url: env.PUBLIC_WAITLIST_VIDEO_URL,
		webmUrl: env.PUBLIC_WAITLIST_VIDEO_WEBM_URL,
		fallbackUrl: env.PUBLIC_WAITLIST_VIDEO_FALLBACK_URL,
		posterUrl: env.PUBLIC_WAITLIST_VIDEO_POSTER_URL,
		duration: env.PUBLIC_WAITLIST_VIDEO_DURATION,
		captionIdUrl: env.PUBLIC_WAITLIST_VIDEO_CAPTION_ID_URL,
		captionEnUrl: env.PUBLIC_WAITLIST_VIDEO_CAPTION_EN_URL,
	});
	return {
		video,
		showStage: Boolean(video) || isTruthyFlag(env.PUBLIC_WAITLIST_VIDEO_STAGE),
	};
}

const DEFAULT_PUBLIC_ASSET_HOSTS = new Set(['assets.nomi.build', 'assets-staging.nomi.build']);

export function resolvePublicAssetUrl(raw: string | undefined, assetsHost?: string): string {
	const trimmed = (raw ?? '').trim();
	if (!trimmed) return '';
	if (trimmed.startsWith('/public/assets/')) return trimmed;
	let parsed: URL;
	try {
		parsed = new URL(trimmed);
	} catch {
		return trimmed;
	}
	const host = parsed.hostname.toLowerCase();
	const configured = (assetsHost ?? '').trim().toLowerCase();
	if (DEFAULT_PUBLIC_ASSET_HOSTS.has(host) || (configured && host === configured)) {
		const cleanPath = parsed.pathname.replace(/^\/+/, '');
		if (cleanPath) return `/public/assets/${cleanPath}${parsed.search}`;
	}
	return trimmed;
}

export function resolveLaunchVideo(env: Record<string, string | undefined>, heroAssetUrl?: string): LaunchVideoConfig {
	const fromEnv = launchVideoFromEnv(env);
	const resolvedHeroUrl = resolvePublicAssetUrl(heroAssetUrl, env.PUBLIC_ASSETS_HOST);
	const inheritEnvExtras = !fromEnv.video;
	const heroVideo = parseLaunchVideo({
		url: resolvedHeroUrl,
		fallbackUrl: inheritEnvExtras ? env.PUBLIC_WAITLIST_VIDEO_FALLBACK_URL : undefined,
		posterUrl: env.PUBLIC_WAITLIST_VIDEO_POSTER_URL || '/waitlist/launch-poster.webp',
		duration: inheritEnvExtras ? env.PUBLIC_WAITLIST_VIDEO_DURATION : undefined,
		captionIdUrl: inheritEnvExtras ? env.PUBLIC_WAITLIST_VIDEO_CAPTION_ID_URL : undefined,
		captionEnUrl: inheritEnvExtras ? env.PUBLIC_WAITLIST_VIDEO_CAPTION_EN_URL : undefined,
	});
	if (heroVideo) {
		return { video: heroVideo, showStage: true, fromHeroAsset: true };
	}
	return fromEnv;
}
