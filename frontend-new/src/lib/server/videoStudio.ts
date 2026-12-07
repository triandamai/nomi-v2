import { apiFetch, type ApiEvent } from './api';
import { loadStudio } from './designStudio';
import { latestVideo, videoMeta, type VideoMeta } from '$lib/design/video';
import type { StudioApproval, StudioPreview } from '$lib/design/designStudio';

export type VideoStudio = {
	video: StudioPreview | null;
	allVersions: StudioPreview[];
	meta: VideoMeta;
	approval: StudioApproval | null;
	versions: number;
};

const DEFAULT_META: VideoMeta = { width: 1280, height: 720, duration: 5, fps: 30 };

/** What Video Studio shows: the chat's video versions, composition metadata, and approval state. */
export async function loadVideo(event: ApiEvent, sessionId: string, wantedVersion?: string | null): Promise<VideoStudio> {
	const { studio } = await loadStudio(event, sessionId);
	const allVersions = (studio?.previews ?? [])
		.filter((preview) => preview.kind === 'video')
		.sort((a, b) => b.version - a.version);
	const wanted = wantedVersion ? Number(wantedVersion) : NaN;
	const video = (Number.isInteger(wanted) && allVersions.find((v) => v.version === wanted)) || latestVideo(allVersions);
	if (!video) return { video: null, allVersions, meta: DEFAULT_META, approval: studio?.approval ?? null, versions: 0 };
	const page = await apiFetch(event, `/api/design/preview/${encodeURIComponent(video.preview_token)}/index.html`, undefined, { signedOut: 'return' }).catch(() => null);
	const meta = page?.ok ? videoMeta(await page.text()) : DEFAULT_META;
	return { video, allVersions, meta, approval: studio?.approval ?? null, versions: allVersions.length };
}
