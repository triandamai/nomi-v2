export type DocsLang = 'en' | 'id';
export type DocListed = { slug: string; title: string; section: string; language: DocsLang; excerpt: string };
export type DocPage = { slug: string; title: string; section: string; language: DocsLang; body: string; updated_at: string };
export type DocSection = { name: string; articles: DocListed[] };

export const docsLang = (asked: string | null, fallback: DocsLang): DocsLang => (asked === 'en' || asked === 'id' ? asked : fallback);

export function docHref(slug: string | null, lang: DocsLang, query = ''): string {
	const params = new URLSearchParams({ lang });
	if (query) params.set('q', query);
	return `/docs${slug ? `/${encodeURIComponent(slug)}` : ''}?${params}`;
}

export function bySection(articles: DocListed[]): DocSection[] {
	const sections = new Map<string, DocListed[]>();
	for (const article of articles) sections.set(article.section, [...(sections.get(article.section) ?? []), article]);
	return [...sections].map(([name, list]) => ({ name, articles: list }));
}
