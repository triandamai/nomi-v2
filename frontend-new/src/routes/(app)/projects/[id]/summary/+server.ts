import { json } from '@sveltejs/kit';
import { loadProject } from '$lib/server/workspace';
import { loadDeck } from '$lib/server/deckStudio';
import type { RequestHandler } from './$types';

// A presentation's facts for the Projects page's detail panel: how many slides its newest deck has,
// which version that is, how many versions there are, and which one is approved.
export const GET: RequestHandler = async (event) => {
	const loaded = await loadProject(event, event.params.id);
	if (!loaded.project) return json({ message: 'not found' }, { status: loaded.status === 403 ? 404 : loaded.status });
	if (loaded.project.kind !== 'presentation') return json({ slides: null, version: null, versions: 0, approved: null });
	const studio = await loadDeck(event, loaded.project.session_id);
	return json({ slides: studio.deck ? studio.slides.length : null, version: studio.deck?.version ?? null, versions: studio.versions, approved: studio.approval?.version ?? null });
};
