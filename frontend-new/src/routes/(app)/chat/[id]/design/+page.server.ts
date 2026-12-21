import { error, isRedirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { OrgList } from '$lib/adapters/api';
import { apiFetch } from '$lib/server/api';
import { loadStudio } from '$lib/server/designStudio';
import { loadBrandKits, type BrandKit } from '$lib/server/workspaces';
import type { PageServerLoad } from './$types';

async function loadActiveBrandKits(event: Parameters<PageServerLoad>[0]): Promise<BrandKit[]> {
	try {
		const res = await apiFetch(event, '/api/orgs');
		if (!res.ok) return [];
		const list = (await res.json().catch(() => null)) as OrgList | null;
		const orgId = list?.project_org_id ?? (list?.orgs.length === 1 ? list.orgs[0]?.id : null);
		if (!orgId) return [];
		const loaded = await loadBrandKits(event, orgId);
		return loaded.ok ? loaded.kits : [];
	} catch (err) {
		if (isRedirect(err)) throw err;
		return [];
	}
}

/** The Design Studio for one chat: its directions, preview versions, feedback, approval, and the version the link asked for. */
export const load: PageServerLoad = async (event) => {
	const [{ status, studio }, brandKits] = await Promise.all([loadStudio(event, event.params.id), loadActiveBrandKits(event)]);
	if (!studio) error(status === 404 || status === 403 ? 404 : 503, { message: m.studio_not_found() });
	return {
		v4: true,
		...studio,
		brandKits,
		title: m.studio_title(),
		wanted: event.url.searchParams.get('version'),
		sessionId: event.params.id,
	};
};
