import type { StudioPreview } from './designStudio';

export type VideoMeta = {
	width: number;
	height: number;
	duration: number;
	fps: number;
};

const COMP_TAG = /<[^>]*\bdata-composition-id\b[^>]*>/i;

function readNumAttr(tag: string, name: string, fallback: number): number {
	const match = new RegExp(`\\b${name}\\s*=\\s*["']([^"']+)["']`, 'i').exec(tag);
	const parsed = match ? Number(match[1]) : NaN;
	return Number.isFinite(parsed) && parsed > 0 ? parsed : fallback;
}

/** Reads dimensions, duration, and fps from the video composition's root element attributes. */
export function videoMeta(html: string): VideoMeta {
	const tag = COMP_TAG.exec(html)?.[0] ?? '';
	return {
		width: Math.round(readNumAttr(tag, 'data-width', 1280)),
		height: Math.round(readNumAttr(tag, 'data-height', 720)),
		duration: readNumAttr(tag, 'data-duration', 5),
		fps: Math.round(readNumAttr(tag, 'data-fps', 30)),
	};
}

/** The chat's newest video preview version. */
export function latestVideo(previews: StudioPreview[]): StudioPreview | null {
	return previews.filter((preview) => preview.kind === 'video').sort((a, b) => b.version - a.version)[0] ?? null;
}

/** Preview URL for the sandboxed video composition iframe. */
export const videoSrc = (token: string) => `/design-preview/${encodeURIComponent(token)}/index.html`;

export function formatDurationLabel(seconds: number): string {
	const safe = Math.max(0, Number.isFinite(seconds) ? seconds : 0);
	if (safe < 60) return `${safe.toFixed(1).replace(/\.0$/, '')}s`;
	const mins = Math.floor(safe / 60);
	const rem = Math.round(safe % 60);
	return `${mins}:${String(rem).padStart(2, '0')}`;
}

export function formatTimecode(ms: number): string {
	const safeMs = Math.max(0, Number.isFinite(ms) ? ms : 0);
	const totalSec = safeMs / 1000;
	const mins = Math.floor(totalSec / 60);
	const secs = Math.floor(totalSec % 60);
	const tenths = Math.floor((safeMs % 1000) / 100);
	return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}.${tenths}`;
}
