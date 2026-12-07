import { listAccounts } from '$lib/server/repo';
import { listWikiPages } from '$lib/server/wiki-repo';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, depends }) => {
	depends('desk:wiki');
	const user = locals.user!;
	const canManageAccess = user.role === 'admin' || user.isFounder;
	const [wikiPages, accounts] = await Promise.all([
		listWikiPages(),
		canManageAccess ? listAccounts() : Promise.resolve([]),
	]);
	return {
		wikiPages,
		canEditWiki: user.canEditWiki,
		canManageAccess,
		accounts,
	};
};
