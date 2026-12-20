import { legalLang } from '$lib/legal/links';
import { loadLegalPage } from '$lib/server/legalPage';
import { getPlatformStatus } from '$lib/server/platform';
import type { PageServerLoad } from './$types';

/** An older published version of a legal document, from its version history ("Riwayat versi"). */
export const load: PageServerLoad = async (event) => {
	const status = await getPlatformStatus(event.fetch);
	return loadLegalPage(event, event.params.doc, legalLang(event.url.searchParams.get('lang')), event.params.version, {
		waitlistOnly: status.beta === 'closed',
	});
};
