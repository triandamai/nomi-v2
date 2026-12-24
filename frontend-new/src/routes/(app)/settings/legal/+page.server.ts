import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { legalDate } from '$lib/legal/dates';
import { ACCEPTED_DOCUMENTS, legalHref, legalPdf, type AcceptedDocument, type LegalLang } from '$lib/legal/links';
import { loadLegalDocuments, loadLegalStatus } from '$lib/server/legal';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:legal');
	const lang: LegalLang = getLocale() === 'en' ? 'en' : 'id';
	const [status, documents] = await Promise.all([loadLegalStatus(event), loadLegalDocuments(event)]);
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
		v4: true,
		lang,
		statusLoaded: status !== null,
		agreed,
		documents:
			documents
				?.filter((doc) => !accepted.includes(doc.slug))
				.map((doc) => ({ slug: doc.slug, version: doc.version, title: doc.titles[lang], about: doc.summaries[lang], href: legalHref(doc.slug, lang), pdf: legalPdf(doc.slug, lang) })) ?? null,
		hrefs: Object.fromEntries(agreed.map((row) => [row.document, legalHref(row.slug, lang)])) as Record<AcceptedDocument, string>,
	};
};
