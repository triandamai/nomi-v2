import { legalLang } from '$lib/legal/links';
import { legalPdfResponse } from '$lib/server/legalPage';
import type { RequestHandler } from './$types';

/** An older version's PDF, from the version history. */
export const GET: RequestHandler = (event) => legalPdfResponse(event, event.params.doc, legalLang(event.url.searchParams.get('lang')), event.params.version);
