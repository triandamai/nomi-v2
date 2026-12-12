export type TrackKind = 'view' | 'manifesto_view' | 'cta_click' | 'submit' | 'submit_error' | 'playground_click';

export type Campaign = { utm_source: string; utm_medium: string; utm_campaign: string };

export const VISITOR_COOKIE = 'nm_vid';
export const EVENTS_PATH = '/waitlist/events';

const YEAR_SECONDS = 60 * 60 * 24 * 365;
const FIELD_LIMIT = 120;

const clip = (value: string | null) => (value ?? '').trim().slice(0, FIELD_LIMIT);

export function campaignFrom(params: URLSearchParams): Campaign {
	return { utm_source: clip(params.get('utm_source')), utm_medium: clip(params.get('utm_medium')), utm_campaign: clip(params.get('utm_campaign')) };
}

export function referrerHost(referrer: string, ownHost: string): string {
	try {
		const host = new URL(referrer).hostname;
		return host === ownHost ? '' : clip(host);
	} catch {
		return '';
	}
}

export function visitorId(doc: Pick<Document, 'cookie'>, newId: () => string = () => crypto.randomUUID()): string {
	const found = doc.cookie.split('; ').find((part) => part.startsWith(`${VISITOR_COOKIE}=`));
	if (found) return found.slice(VISITOR_COOKIE.length + 1);
	const id = newId();
	doc.cookie = `${VISITOR_COOKIE}=${id}; Path=/; Max-Age=${YEAR_SECONDS}; SameSite=Lax`;
	return id;
}

export type TrackContext = { url: URL; referrer: string; doc: Pick<Document, 'cookie'>; send: typeof fetch };

export function track(kind: TrackKind, { url, referrer, doc, send }: TrackContext): void {
	const body = { kind, path: url.pathname, referrer_host: referrerHost(referrer, url.hostname), ...campaignFrom(url.searchParams), visitor_id: visitorId(doc) };
	send(EVENTS_PATH, { method: 'POST', keepalive: true, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }).catch(() => undefined);
}

export function trackHere(kind: TrackKind): void {
	track(kind, { url: new URL(location.href), referrer: document.referrer, doc: document, send: fetch });
}
