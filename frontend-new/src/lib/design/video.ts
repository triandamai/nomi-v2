import type { StudioPreview } from './designStudio';

// A video Sora made (a HyperFrames composition on Nomi's video runtime, `_runtime/video/`): a root
// with the canvas and the length, and one host per scene (`data-composition-src`) with its start, its
// length, and optionally its name (`data-name`) and its script (`data-notes`). The runtime plays it in
// the frame and reports `{type: 'nomi-video-state', …}`; the Studio sends `{type: 'nomi-video', action}`.

export type VideoScene = { id: string; name: string; start: number; duration: number; notes: string };
export type VideoOutline = { duration: number; width: number; height: number; fps: number; scenes: VideoScene[] };
export type VideoState = VideoOutline & { time: number; playing: boolean; scene: string };

const decode = (value: string) =>
	value
		.replace(/&nbsp;/g, ' ')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&#39;|&apos;/g, "'")
		.replace(/&quot;/g, '"')
		.replace(/&amp;/g, '&')
		.trim();

const attributes = (tag: string) => {
	const found: Record<string, string> = {};
	for (const match of tag.matchAll(/([\w-]+)\s*=\s*("([^"]*)"|'([^']*)')/g)) found[match[1].toLowerCase()] = decode(match[3] ?? match[4] ?? '');
	return found;
};

const positive = (value: string | undefined, fallback: number) => {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : fallback;
};

/** "the-stall" → "The stall": a scene's name when Sora gave it none. */
const titled = (id: string) => {
	const words = id.replace(/[-_]+/g, ' ').trim();
	return words ? words.charAt(0).toUpperCase() + words.slice(1) : '';
};

/** The video's canvas, length and scenes, read from its root page (as the runtime reads them). */
export function videoOutline(html: string): VideoOutline | null {
	const tags = [...html.matchAll(/<[a-z][\w-]*\b[^>]*>/gi)].map((match) => attributes(match[0]));
	const root = tags.find((tag) => 'data-composition-id' in tag && 'data-duration' in tag);
	if (!root) return null;
	const duration = positive(root['data-duration'], 5);
	const ends: Record<string, number> = {};
	const scenes: VideoScene[] = [];
	for (const tag of tags) {
		if (!('data-composition-src' in tag)) continue;
		const id = tag['data-composition-id'] || tag.id || '';
		const reference = /^([\w-]+)\s+\+\s+([\d.]+)$/.exec(tag['data-start'] ?? '');
		const start = reference && reference[1] in ends ? ends[reference[1]] + Number(reference[2]) : Math.max(0, Number(tag['data-start']) || 0);
		const end = Math.min(start + positive(tag['data-duration'], duration - start), duration);
		ends[id] = end;
		scenes.push({ id, name: tag['data-name'] || tag['data-label'] || titled(id), start: Math.round(start * 1000), duration: Math.round((end - start) * 1000), notes: tag['data-notes'] ?? '' });
	}
	return { duration: Math.round(duration * 1000), width: positive(root['data-width'], 1920), height: positive(root['data-height'], 1080), fps: positive(root['data-fps'], 30), scenes };
}

/** The chat's newest video version. */
export function latestVideo(previews: StudioPreview[]): StudioPreview | null {
	return previews.filter((preview) => preview.kind === 'video').sort((a, b) => b.version - a.version)[0] ?? null;
}

/** The video's page, served sandboxed with the version's files; the runtime plays it. */
export const videoSrc = (token: string) => `/design-preview/${encodeURIComponent(token)}/index.html`;

const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value);

const isScene = (value: unknown): value is VideoScene => {
	const scene = value as VideoScene | null;
	return !!scene && typeof scene.id === 'string' && typeof scene.name === 'string' && isNumber(scene.start) && isNumber(scene.duration) && typeof scene.notes === 'string';
};

/** What the runtime reported, when the message is its report. */
export function readVideoState(data: unknown): VideoState | null {
	const d = data as Record<string, unknown> | null;
	if (!d || d.type !== 'nomi-video-state' || !isNumber(d.time) || !isNumber(d.duration)) return null;
	return {
		time: d.time,
		duration: d.duration,
		playing: d.playing === true,
		scene: typeof d.scene === 'string' ? d.scene : '',
		scenes: Array.isArray(d.scenes) ? d.scenes.filter(isScene) : [],
		width: isNumber(d.width) ? d.width : 1920,
		height: isNumber(d.height) ? d.height : 1080,
		fps: isNumber(d.fps) ? d.fps : 30,
	};
}

const two = (n: number) => String(n).padStart(2, '0');

/** A point in the video, as the player shows it: "00:07". */
export const clock = (ms: number) => {
	const seconds = Math.floor(Math.max(0, ms) / 1000);
	return `${two(Math.floor(seconds / 60))}:${two(seconds % 60)}`;
};

/** The video's length in the Studio's line: "0:12". */
export const videoLength = (ms: number) => {
	const seconds = Math.round(Math.max(0, ms) / 1000);
	return `${Math.floor(seconds / 60)}:${two(seconds % 60)}`;
};

/** A scene's length: "5s", "2.5s". */
export const sceneLength = (ms: number) => `${Math.round(ms / 100) / 10}s`;

/** The render's size and rate: "1080p · 30 fps" (the short side, as video sizes are named). */
export const videoSpec = (width: number, height: number, fps: number) => `${Math.min(width, height)}p · ${fps} fps`;
