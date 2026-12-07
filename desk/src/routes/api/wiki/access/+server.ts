import { actorName, body, invalid, me, ok, requireWikiManager } from '$lib/server/api';
import { log, setUserWikiAccess, updateMember } from '$lib/server/repo';
import { parseWikiAccess } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ request, locals }) => {
	requireWikiManager(locals);
	const r = parseWikiAccess(await body(request));
	if (!r.ok) return invalid(r.errors);
	if (r.value.memberId) {
		await updateMember(r.value.memberId, { canEditWiki: r.value.canEditWiki });
	}
	if (r.value.userId) {
		await setUserWikiAccess(r.value.userId, r.value.canEditWiki);
	}
	const actionWord = r.value.canEditWiki ? 'granted' : 'revoked';
	await log(me(locals), `${actorName(locals)} ${actionWord} Wiki edit access`, '/wiki');
	return ok();
};
