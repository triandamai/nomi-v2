const DAY_MS = 24 * 60 * 60 * 1000;
const JAKARTA_OFFSET_MS = 7 * 60 * 60 * 1000;

export function launchDateLabel(isoDate: string, locale: string): string {
	return new Intl.DateTimeFormat(locale === 'en' ? 'en-GB' : 'id-ID', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${isoDate}T00:00:00Z`));
}

export function daysUntil(isoDate: string, now: Date): number {
	const launch = Date.parse(`${isoDate}T00:00:00Z`);
	const today = Math.floor((now.getTime() + JAKARTA_OFFSET_MS) / DAY_MS) * DAY_MS;
	return Math.max(0, Math.round((launch - today) / DAY_MS));
}
