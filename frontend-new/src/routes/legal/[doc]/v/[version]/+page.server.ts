import { legalLang } from '$lib/legal/links';
import { loadLegalPage } from '$lib/server/legalPage';
import type { PageServerLoad } from './$types';

/** An older published version of a legal document, from its version history ("Riwayat versi"). */
export const load: PageServerLoad = (event) => loadLegalPage(event, event.params.doc, legalLang(event.url.searchParams.get('lang')), event.params.version);
