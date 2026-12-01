import type { LegalLang } from './links';

/** A legal date as the document's language writes it ("1 Januari 2027", "1 January 2027"), in Jakarta; null when there's none. */
export function legalDate(iso: string | null | undefined, lang: LegalLang): string | null {
	if (!iso) return null;
	const date = new Date(iso);
	if (Number.isNaN(date.getTime())) return null;
	return new Intl.DateTimeFormat(lang === 'en' ? 'en-GB' : 'id-ID', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'Asia/Jakarta' }).format(date);
}
