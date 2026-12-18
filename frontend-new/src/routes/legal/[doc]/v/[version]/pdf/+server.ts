import { legalLang } from '$lib/legal/links';
import { legalPdfResponse } from '$lib/server/legalPage';
import { getPlatformStatus } from '$lib/server/platform';
import type { RequestHandler } from './$types';

/** An older version's PDF, from the version history. */
export const GET: RequestHandler = async (event) => {
	const status = await getPlatformStatus(event.fetch);
	return legalPdfResponse(event, event.params.doc, legalLang(event.url.searchParams.get('lang')), event.params.version, {
		waitlistOnly: status.beta === 'closed',
	});
};
