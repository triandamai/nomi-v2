import { renderWikiExportMarkdown } from '$lib/domain/wiki';
import { listWikiPages } from '$lib/server/wiki-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url }) => {
	const pages = await listWikiPages();
	return new Response(renderWikiExportMarkdown(pages, url.origin), {
		headers: {
			'content-type': 'text/markdown; charset=utf-8',
			'cache-control': 'private, no-store',
		},
	});
};
