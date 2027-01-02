import type { LogFeed } from '$lib/admin/api';
import type { ApiEvent } from './api';
import { getJson, mustLoad } from './admin';

export type LogName = 'sandboxes' | 'sandboxes/projects' | 'turns' | 'builds' | 'deployments';

/** One page of an Observability log (observability: view): `?query=&problems=true&page=`, all of it or one project's. */
export async function loadLog<Entry>(event: ApiEvent & { url: URL }, log: LogName, project?: string) {
	const query = event.url.searchParams.get('query')?.trim() ?? '';
	const problems = event.url.searchParams.get('problems') === 'true';
	const page = Number.parseInt(event.url.searchParams.get('page') ?? '1', 10);
	const asked = new URLSearchParams();
	if (query) asked.set('q', query);
	if (problems) asked.set('problems', 'true');
	if (page > 1) asked.set('page', String(page));
	if (project) asked.set('project', project);
	const search = asked.size > 0 ? `?${asked}` : '';
	return { query, problems, feed: mustLoad(await getJson<LogFeed<Entry>>(event, `/api/admin/logs/${log}${search}`)) };
}
