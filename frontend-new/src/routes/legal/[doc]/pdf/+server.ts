import { legalLang } from '$lib/legal/links';
import { legalPdfResponse } from '$lib/server/legalPage';
import type { RequestHandler } from './$types';

/** "Unduh PDF": the version in effect, made from the backend's text on request. */
export const GET: RequestHandler = (event) => legalPdfResponse(event, event.params.doc, legalLang(event.url.searchParams.get('lang')));
