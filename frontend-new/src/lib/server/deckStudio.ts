import { apiFetch, type ApiEvent } from './api';
import { loadStudio } from './designStudio';
import { deckOutline, latestDeck, type Slide } from '$lib/design/deck';
import type { StudioApproval, StudioPreview } from '$lib/design/designStudio';

export type DeckStudio = { deck: StudioPreview | null; slides: Slide[]; approval: StudioApproval | null; /** How many deck versions Sora saved. */ versions: number };

/** What Presentation Studio shows: the chat's newest deck version, its slides and notes, and what's approved. */
export async function loadDeck(event: ApiEvent, sessionId: string): Promise<DeckStudio> {
	const { studio } = await loadStudio(event, sessionId);
	const deck = latestDeck(studio?.previews ?? []);
	const versions = (studio?.previews ?? []).filter((preview) => preview.kind === 'deck').length;
	if (!deck) return { deck: null, slides: [], approval: studio?.approval ?? null, versions };
	const page = await apiFetch(event, `/api/design/preview/${encodeURIComponent(deck.preview_token)}/index.html`, undefined, { signedOut: 'return' }).catch(() => null);
	const slides = page?.ok ? deckOutline(await page.text()) : [];
	return { deck, slides, approval: studio?.approval ?? null, versions };
}
