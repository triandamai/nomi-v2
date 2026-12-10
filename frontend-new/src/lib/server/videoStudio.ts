import { apiFetch, type ApiEvent } from './api';
import { loadStudio } from './designStudio';
import { latestVideo, videoOutline, type VideoOutline } from '$lib/design/video';
import type { StudioApproval, StudioPreview } from '$lib/design/designStudio';

export type VideoStudio = { video: StudioPreview | null; outline: VideoOutline | null; approval: StudioApproval | null };

/** What Video Maker Studio shows: the chat's newest video version, its scenes and length, and what's approved. */
export async function loadVideo(event: ApiEvent, sessionId: string): Promise<VideoStudio> {
	const { studio } = await loadStudio(event, sessionId);
	const video = latestVideo(studio?.previews ?? []);
	const approval = studio?.approval ?? null;
	if (!video) return { video: null, outline: null, approval };
	const page = await apiFetch(event, `/api/design/preview/${encodeURIComponent(video.preview_token)}/index.html`, undefined, { signedOut: 'return' }).catch(() => null);
	const outline = page?.ok ? videoOutline(await page.text()) : null;
	return { video, outline, approval };
}
