import { legalLang } from '$lib/legal/links';
import { legalPdfResponse } from '$lib/server/legalPage';
import { getPlatformStatus } from '$lib/server/platform';
import type { RequestHandler } from './$types';

/** "Unduh PDF": the version in effect, made from the backend's text on request. */
export const GET: RequestHandler = async (event) => {
	const status = await getPlatformStatus(event.fetch);
	return legalPdfResponse(event, event.params.doc, legalLang(event.url.searchParams.get('lang')), undefined, {
		waitlistOnly: status.beta === 'closed',
	});
};
