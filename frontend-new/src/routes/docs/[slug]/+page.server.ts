import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { docHref } from '$lib/documentation/docs';
import { readDoc } from '$lib/server/docs';
import { renderMarkdown } from '$lib/server/markdown';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params, fetch, parent }) => {
	const { lang, all } = await parent();
	const article = await readDoc(fetch, params.slug, lang);
	if (!article) error(503, { message: m.docs_failed() });
	if (article === 'missing') error(404, { message: m.docs_missing() });
	const seo: PageSeo = {
		title: `${article.title} · Nomi`,
		description: all?.find((one) => one.slug === article.slug)?.excerpt || undefined,
		robots: 'index',
		canonicalPath: docHref(article.slug, article.language),
	};
	return { article: { slug: article.slug, title: article.title, section: article.section, updated: article.updated_at, language: article.language }, html: await renderMarkdown(article.body, { links: 'external-new-tab' }), seo };
};
