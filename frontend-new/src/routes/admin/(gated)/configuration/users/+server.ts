import { json } from '@sveltejs/kit';
import { getJson } from '$lib/server/admin';
import type { RequestHandler } from './$types';

type AdminUserSummary = { id: string; email: string };
type AdminUsersResponse = { users: AdminUserSummary[]; total: number };

export const GET: RequestHandler = async (event) => {
	const query = (event.url.searchParams.get('query') ?? '').trim();
	const params = new URLSearchParams({ page: '1', page_size: '20' });
	if (query) params.set('query', query);
	const res = await getJson<AdminUsersResponse>(event, `/api/admin/users?${params.toString()}`);
	if (!res.ok) {
		return json({ users: [], error: res.problem.message }, { status: res.problem.status >= 400 ? res.problem.status : 500 });
	}
	return json({ users: res.data.users.map((u) => ({ id: u.id, email: u.email })) });
};
