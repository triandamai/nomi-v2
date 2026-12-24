import type { DocListed, DocPage, DocsLang } from '$lib/documentation/docs';
import { apiUrl } from './api';
import { withTimeout } from './publicCache';

const TIMEOUT_MS = 5_000;

export async function listDocs(fetchFn: typeof fetch, lang: DocsLang, query = ''): Promise<DocListed[] | null> {
	const params = new URLSearchParams({ lang });
	if (query) params.set('q', query);
	const response = await fetchFn(apiUrl(`/api/docs?${params}`), withTimeout(undefined, TIMEOUT_MS)).catch(() => null);
	return response?.ok ? ((await response.json()) as DocListed[]) : null;
}

export async function readDoc(fetchFn: typeof fetch, slug: string, lang: DocsLang): Promise<DocPage | 'missing' | null> {
	const response = await fetchFn(apiUrl(`/api/docs/${encodeURIComponent(slug)}?lang=${lang}`), withTimeout(undefined, TIMEOUT_MS)).catch(() => null);
	if (response?.status === 404) return 'missing';
	return response?.ok ? ((await response.json()) as DocPage) : null;
}
