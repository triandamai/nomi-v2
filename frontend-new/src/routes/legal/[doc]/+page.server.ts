import { legalLang } from '$lib/legal/links';
import { loadLegalPage } from '$lib/server/legalPage';
import type { PageServerLoad } from './$types';

/**
 * A legal document (Legal / Document PiBXC, qztwV; phone aDkvW, Bau7V), public: the version in
 * effect, from the backend (edited in Admin), in the binding Indonesian or `?lang=en`.
 */
export const load: PageServerLoad = (event) => loadLegalPage(event, event.params.doc, legalLang(event.url.searchParams.get('lang')));
