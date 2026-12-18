// The legal documents' addresses. Their text, versions and titles come from the backend (edited in
// Admin): these are only the paths, and the documents the footer and the consent gate name.

/** The documents Nomi publishes from the start, in the hub's order (Legal / Hub, x9WKt). */
export const LEGAL_SLUGS = ['privasi', 'ketentuan', 'penggunaan', 'pembayaran', 'cookie', 'ai', 'sub-pemroses', 'laporan', 'penyelenggara'] as const;
export type KnownLegalSlug = (typeof LEGAL_SLUGS)[number];

/** During waitlist launch, only Terms of Service and Privacy Policy are displayed publicly. */
export const WAITLIST_LEGAL_SLUGS = ['ketentuan', 'privasi'] as const;
export const isWaitlistLegalSlug = (slug: string): boolean => slug === 'ketentuan' || slug === 'privasi';

/** Indonesian is the binding version; English is a translation. */
export const LEGAL_LANGS = ['id', 'en'] as const;
export type LegalLang = (typeof LEGAL_LANGS)[number];

/** The backend's names for the two documents a person accepts (`/api/legal/status`, `/accept`), and their pages. */
export const ACCEPTED_DOCUMENTS = { terms: 'ketentuan', privacy: 'privasi' } as const satisfies Record<string, KnownLegalSlug>;
export type AcceptedDocument = keyof typeof ACCEPTED_DOCUMENTS;

/** A slug an admin can give a document: lower-case words joined by dashes. */
export const isLegalSlug = (value: string) => /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(value);

/** The language from `?lang=`: English only when asked for. */
export const legalLang = (value: string | null | undefined): LegalLang => (value === 'en' ? 'en' : 'id');

const query = (lang: LegalLang) => (lang === 'en' ? '?lang=en' : '');

/** A document's current page, in a language. */
export const legalHref = (slug: string, lang: LegalLang) => `/legal/${slug}${query(lang)}`;

/** An older published version's page. */
export const legalVersionHref = (slug: string, version: string, lang: LegalLang) => `/legal/${slug}/v/${encodeURIComponent(version)}${query(lang)}`;

/** A document's PDF, made on request: the current version, or the one named. */
export const legalPdf = (slug: string, lang: LegalLang, version?: string) => `/legal/${slug}${version ? `/v/${encodeURIComponent(version)}` : ''}/pdf${query(lang)}`;
