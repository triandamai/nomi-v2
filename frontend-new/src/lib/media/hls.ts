export type StreamVideoOptions = {
	src: string;
	fallbackSrc?: string;
	autoplay?: boolean;
	onReady?: () => void;
	onError?: () => void;
};

function cleanPath(raw: string): string {
	return raw.trim().split('?')[0].split('#')[0].toLowerCase();
}

export function isHlsSource(raw: string | null | undefined): boolean {
	if (!raw) return false;
	return cleanPath(raw).endsWith('.m3u8');
}

export function isVideoSource(raw: string | null | undefined): boolean {
	if (!raw) return false;
	const clean = cleanPath(raw);
	return /\.(m3u8|mp4|webm|mov|m4v|ogg)$/.test(clean);
}

function tryPlay(el: HTMLVideoElement, onReady?: () => void) {
	const attempt = el.play?.();
	if (attempt && typeof attempt.catch === 'function') {
		attempt.catch(() => {
			onReady?.();
		});
	}
}

export function attachStreamVideo(el: HTMLVideoElement, options: StreamVideoOptions): () => void {
	const src = options.src.trim();
	const fallbackSrc = options.fallbackSrc?.trim();
	const autoplay = options.autoplay ?? false;

	if (!src) return () => {};

	if (!isHlsSource(src)) {
		if (el.getAttribute('src') !== src) {
			el.src = src;
		}
		if (el.readyState >= 2) options.onReady?.();
		if (autoplay) tryPlay(el, options.onReady);
		return () => {
			el.pause();
			if (el.hasAttribute('src')) {
				el.removeAttribute('src');
				el.load();
			}
		};
	}

	let cancelled = false;
	let destroyHls: (() => void) | null = null;
	let usedFallback = false;

	const switchToFallback = () => {
		if (usedFallback || !fallbackSrc) return false;
		usedFallback = true;
		el.src = fallbackSrc;
		if (autoplay) tryPlay(el, options.onReady);
		return true;
	};

	import('hls.js')
		.then(({ default: Hls }) => {
			if (cancelled) return;
			if (Hls.isSupported()) {
				const hls = new Hls({
					enableWorker: true,
					lowLatencyMode: false,
					maxBufferLength: 12,
					maxMaxBufferLength: 24,
					backBufferLength: 30,
					startLevel: -1,
				});
				let mediaRecovered = false;
				destroyHls = () => hls.destroy();
				hls.on(Hls.Events.MANIFEST_PARSED, () => {
					if (cancelled) return;
					options.onReady?.();
					if (autoplay) tryPlay(el, options.onReady);
				});
				hls.on(Hls.Events.ERROR, (_event, data) => {
					if (cancelled || !data.fatal) return;
					if (data.type === Hls.ErrorTypes.MEDIA_ERROR && !mediaRecovered) {
						mediaRecovered = true;
						hls.recoverMediaError();
						return;
					}
					hls.destroy();
					destroyHls = null;
					if (switchToFallback()) return;
					options.onError?.();
				});
				hls.loadSource(src);
				hls.attachMedia(el);
				return;
			}
			if (el.canPlayType('application/vnd.apple.mpegurl') !== '') {
				el.src = src;
				if (autoplay) tryPlay(el, options.onReady);
				return;
			}
			if (switchToFallback()) return;
			options.onError?.();
		})
		.catch(() => {
			if (cancelled) return;
			if (el.canPlayType('application/vnd.apple.mpegurl') !== '') {
				el.src = src;
				if (autoplay) tryPlay(el, options.onReady);
				return;
			}
			if (switchToFallback()) return;
			options.onError?.();
		});

	return () => {
		cancelled = true;
		destroyHls?.();
		destroyHls = null;
		el.pause();
		if (el.hasAttribute('src')) {
			el.removeAttribute('src');
			el.load();
		}
	};
}
