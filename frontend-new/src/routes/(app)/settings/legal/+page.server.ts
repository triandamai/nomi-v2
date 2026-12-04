import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import type { EmailPreferences } from '$lib/adapters/api';
import { legalDate } from '$lib/legal/dates';
import { ACCEPTED_DOCUMENTS, legalHref, legalPdf, type AcceptedDocument, type LegalLang } from '$lib/legal/links';
import { apiFetch } from '$lib/server/api';
import { loadLegalDocuments, loadLegalStatus } from '$lib/server/legal';
import { fail } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

/** Where "Download my data" stands (`GET /api/account/export`). */
export type ExportJob = { kind: 'none' } | { kind: 'preparing' } | { kind: 'ready'; sizeBytes: number; expiresAt: string } | { kind: 'failed' } | { kind: 'unavailable' };

type ExportStatus = { status: 'pending' | 'building' | 'ready' | 'failed'; size_bytes: number | null; expires_at: string | null } | null;

async function loadExport(event: Parameters<PageServerLoad>[0]): Promise<ExportJob> {
	try {
		const response = await apiFetch(event, '/api/account/export');
		if (!response.ok) return { kind: 'unavailable' };
		const job = (await response.json()) as ExportStatus;
		if (!job) return { kind: 'none' };
		if (job.status === 'ready' && job.expires_at) return { kind: 'ready', sizeBytes: job.size_bytes ?? 0, expiresAt: job.expires_at };
		if (job.status === 'failed') return { kind: 'failed' };
		return { kind: 'preparing' };
	} catch {
		return { kind: 'unavailable' };
	}
}

/**
 * Settings › Terms & privacy (App / Settings / Legal B3fkH, J8sAi; phone y4fTZ, fqucL): what the
 * person agreed to and when (the backend's record), every other published document with its PDF in
 * their language, and their data: whether news and offers are on (set in General › Notifications),
 * how to reach legal@, where to delete the account, and "Download my data" (UU PDP Art. 13): the
 * export is made by the backend's worker and downloaded through ./export while it lasts. What can't be loaded is said, not guessed.
 */
export const load: PageServerLoad = async (event) => {
	event.depends('app:legal');
	const lang: LegalLang = getLocale() === 'en' ? 'en' : 'id';
	const [status, documents, preferences, exportJob] = await Promise.all([
		loadLegalStatus(event),
		loadLegalDocuments(event),
		apiFetch(event, '/api/notifications/preferences')
			.then((response) => (response.ok ? (response.json() as Promise<EmailPreferences>) : null))
			.catch(() => null),
		loadExport(event),
	]);
	const accepted: string[] = Object.values(ACCEPTED_DOCUMENTS);
	const agreed = (Object.keys(ACCEPTED_DOCUMENTS) as AcceptedDocument[]).map((document) => {
		const slug = ACCEPTED_DOCUMENTS[document];
		const row = status?.documents.find((item) => item.document === document || item.document === slug);
		const published = documents?.find((item) => item.slug === slug);
		const version = row?.current ?? published?.version ?? null;
		return {
			document,
			slug,
			version,
			effective: legalDate(published?.effectiveAt, lang),
			accepted: row?.accepted ?? null,
			acceptedAt: row?.acceptedAt ?? null,
			current: Boolean(version) && row?.accepted === version,
		};
	});
	return {
		title: m.settings_legal(),
		lang,
		statusLoaded: status !== null,
		agreed,
		documents:
			documents
				?.filter((doc) => !accepted.includes(doc.slug))
				.map((doc) => ({ slug: doc.slug, version: doc.version, title: doc.titles[lang], about: doc.summaries[lang], href: legalHref(doc.slug, lang), pdf: legalPdf(doc.slug, lang) })) ?? null,
		hrefs: Object.fromEntries(agreed.map((row) => [row.document, legalHref(row.slug, lang)])) as Record<AcceptedDocument, string>,
		promos: typeof preferences?.email_promos === 'boolean' ? preferences.email_promos : null,
		exportJob,
	};
};

export const actions: Actions = {
	/** "Download my data": asks the backend to make the export; the page then shows it's on its way. */
	requestExport: async (event) => {
		try {
			const response = await apiFetch(event, '/api/account/export', { method: 'POST' });
			if (response.ok) return { action: 'requestExport', ok: true as const };
		} catch {
			// Unreachable: said below.
		}
		return fail(502, { action: 'requestExport', ok: false as const });
	},
};
