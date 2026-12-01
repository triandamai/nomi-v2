import { isRedirect } from '@sveltejs/kit';
import type { EmailPreferences } from '$lib/adapters/api';
import type { LegalLang } from '$lib/legal/links';
import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';
import type { Outcome } from './chat';
import { renderMarkdown } from './markdown';

// The legal documents on the server: the published documents (`GET /api/legal/documents`, edited
// in Admin), one in a language and version, what the person has agreed to (`GET /api/legal/status`),
// agreeing (`POST /api/legal/accept`), and a document's Markdown as a page with its table of
// contents. The status never stands in anyone's way: a backend that can't say (one without the
// legal routes yet, one that's down) lets the person through, as if nothing were owed.

/** One document the person accepts: its current version and the one they agreed to, if any. */
export type LegalDocumentStatus = { document: string; current: string; accepted: string | null; acceptedAt: string | null };

export type LegalStatus = {
	/** Something is owed: a document never agreed to, or an older version of one. */
	outdated: boolean;
	/** Nothing was ever agreed to: a new account, on whichever way it was made. */
	welcome: boolean;
	documents: LegalDocumentStatus[];
};

type StatusBody = { outdated?: unknown; documents?: { document?: unknown; current_version?: unknown; accepted_version?: unknown; accepted_at?: unknown }[] };

const text = (value: unknown) => (typeof value === 'string' ? value : null);

/** The person's status, or null when the backend can't say. Never signs anyone out. */
export async function loadLegalStatus(event: ApiEvent): Promise<LegalStatus | null> {
	try {
		const response = await apiFetch(event, '/api/legal/status', undefined, { signedOut: 'return' });
		if (!response.ok) return null;
		const body = (await response.json()) as StatusBody;
		if (!Array.isArray(body.documents)) return null;
		const documents = body.documents.flatMap((row) => {
			const document = text(row.document);
			const current = text(row.current_version);
			return document && current ? [{ document, current, accepted: text(row.accepted_version), acceptedAt: text(row.accepted_at) }] : [];
		});
		return { outdated: body.outdated === true, welcome: documents.length > 0 && documents.every((row) => row.accepted === null), documents };
	} catch (error) {
		if (isRedirect(error)) throw error;
		return null;
	}
}

/** What the gate asks for: the Terms and the Privacy Policy, together. */
const ACCEPTED = ['terms', 'privacy'];

async function call(event: ApiEvent, path: string, init?: RequestInit): Promise<Response> {
	try {
		return await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

/**
 * Agrees to the Terms and the Privacy Policy from the web; with `marketing` (the welcome's unticked
 * opt-in, ticked) news and offers by email are turned on too, keeping the account email as it was.
 * The agreement counts even if that second save fails: it can be changed in Settings.
 */
export async function acceptLegal(event: ApiEvent, { marketing }: { marketing: boolean }): Promise<Outcome<void>> {
	const response = await call(event, '/api/legal/accept', { method: 'POST', body: JSON.stringify({ documents: ACCEPTED, channel: 'web' }) });
	if (!response.ok) return { ok: false, status: response.status, message: (await readApiError(response)).message };
	if (marketing) {
		const current = await call(event, '/api/notifications/preferences');
		const preferences = current.ok ? ((await current.json()) as Partial<EmailPreferences>) : {};
		await call(event, '/api/notifications/preferences', { method: 'PUT', body: JSON.stringify({ email_account: preferences.email_account ?? true, email_promos: true }) });
	}
	return { ok: true, data: undefined };
}

/** A published document as the hub lists it. */
export type LegalSummary = {
	slug: string;
	version: string;
	effectiveAt: string | null;
	requiresAcceptance: boolean;
	titles: Record<LegalLang, string>;
	summaries: Record<LegalLang, string>;
};

export type LegalHistoryItem = { version: string; effectiveAt: string | null; publishedAt: string | null; material: boolean };

/** One published version of a document, in one language. */
export type LegalDoc = {
	slug: string;
	lang: LegalLang;
	version: string;
	title: string;
	summary: string;
	/** The Markdown, as written in Admin. */
	body: string;
	effectiveAt: string | null;
	publishedAt: string | null;
	/** Every published version, newest first. */
	history: LegalHistoryItem[];
};

type Raw = Record<string, unknown>;
const pair = (value: unknown): Record<LegalLang, string> => {
	const both = (value ?? {}) as Raw;
	const id = text(both.id) ?? '';
	return { id, en: text(both.en) ?? id };
};

/** Read as the visitor (signed in or not), never sending anyone to sign in; null when it can't be read. */
async function publicRead(event: ApiEvent, path: string): Promise<Response | null> {
	try {
		return await apiFetch(event, path, undefined, { signedOut: 'return' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return null;
	}
}

/** The published documents, for the hub and the lists; null when the backend can't say. */
export async function loadLegalDocuments(event: ApiEvent): Promise<LegalSummary[] | null> {
	const response = await publicRead(event, '/api/legal/documents');
	if (!response?.ok) return null;
	const body = (await response.json().catch(() => null)) as Raw[] | { documents?: Raw[] } | null;
	const rows = Array.isArray(body) ? body : Array.isArray(body?.documents) ? body.documents : null;
	if (!rows) return null;
	return rows.flatMap((row) => {
		const slug = text(row.slug);
		const version = text(row.version);
		return slug && version
			? [{ slug, version, effectiveAt: text(row.effective_at), requiresAcceptance: row.requires_acceptance === true, titles: pair(row.titles), summaries: pair(row.summaries) }]
			: [];
	});
}

/**
 * One document in `lang`, the current version or `version`: 'missing' when nothing of it is
 * published (a 404), null when the backend can't answer.
 */
export async function loadLegalDocument(event: ApiEvent, slug: string, lang: LegalLang, version?: string): Promise<LegalDoc | 'missing' | null> {
	const path = `/api/legal/documents/${encodeURIComponent(slug)}${version ? `/versions/${encodeURIComponent(version)}` : ''}?lang=${lang}`;
	const response = await publicRead(event, path);
	if (response?.status === 404) return 'missing';
	if (!response?.ok) return null;
	const row = (await response.json().catch(() => null)) as Raw | null;
	const shown = text(row?.version);
	if (!row || !shown) return null;
	const history = Array.isArray(row.history) ? (row.history as Raw[]) : [];
	return {
		slug: text(row.slug) ?? slug,
		lang: row.lang === 'en' ? 'en' : row.lang === 'id' ? 'id' : lang,
		version: shown,
		title: text(row.title) ?? slug,
		summary: text(row.summary) ?? '',
		body: text(row.body_md) ?? '',
		effectiveAt: text(row.effective_at),
		publishedAt: text(row.published_at),
		history: history.flatMap((item) => {
			const itemVersion = text(item.version);
			return itemVersion ? [{ version: itemVersion, effectiveAt: text(item.effective_at), publishedAt: text(item.published_at), material: item.material === true }] : [];
		}),
	};
}

export type LegalPage = { html: string; toc: { id: string; label: string }[] };

const ENTITIES: Record<string, string> = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#39;': "'" };
const plain = (html: string) => html.replace(/<[^>]*>/g, '').replace(/&(amp|lt|gt|quot|#39);/g, (entity) => ENTITIES[entity] ?? entity);
const attribute = (value: string) => value.replace(/&/g, '&amp;').replace(/"/g, '&quot;');

/** Each body cell names its column (`data-label`), so a phone can stack a table's rows. */
function labelCells(html: string): string {
	return html.replace(/<table>([\s\S]*?)<\/table>/g, (table: string) => {
		const labels = [...table.matchAll(/<th[^>]*>([\s\S]*?)<\/th>/g)].map((match) => plain(match[1]).trim());
		return table.replace(/<tr>([\s\S]*?)<\/tr>/g, (row: string, cells: string) => {
			let index = 0;
			return `<tr>${cells.replace(/<td([^>]*)>/g, (_: string, rest: string) => `<td${rest} data-label="${attribute(labels[index++] ?? '')}">`)}</tr>`;
		});
	});
}

/**
 * A document's Markdown as HTML, its links kept on the page (other sites open a new tab), and its
 * sections. An English reader following a link to another document stays in English.
 */
export async function renderLegal(body: string, lang: LegalLang = 'id'): Promise<LegalPage> {
	const source = lang === 'en' ? body.replace(/\]\(\/legal\/([a-z0-9-]+)\)/g, '](/legal/$1?lang=en)') : body;
	const html = labelCells(await renderMarkdown(source, { links: 'external-new-tab', headingIds: true }));
	const toc = [...html.matchAll(/<h2 id="([^"]+)">([\s\S]*?)<\/h2>/g)].map((match) => ({ id: match[1], label: plain(match[2]).trim() }));
	return { html, toc };
}
