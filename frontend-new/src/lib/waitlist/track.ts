export type TrackKind = 'view' | 'manifesto_view' | 'cta_click' | 'submit' | 'submit_error' | 'playground_click';

export type Campaign = { utm_source: string; utm_medium: string; utm_campaign: string };

export const EVENTS_PATH = '/waitlist/events';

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

export type TrackContext = { url: URL; referrer: string; send: typeof fetch };

export function track(kind: TrackKind, { url, referrer, send }: TrackContext): void {
	const body = { kind, path: url.pathname, referrer_host: referrerHost(referrer, url.hostname), ...campaignFrom(url.searchParams) };
	send(EVENTS_PATH, { method: 'POST', keepalive: true, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }).catch(() => undefined);
}

export function trackHere(kind: TrackKind): void {
	track(kind, { url: new URL(location.href), referrer: document.referrer, send: fetch });
}
