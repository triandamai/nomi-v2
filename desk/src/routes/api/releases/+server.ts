import { body, invalid, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { createDraft } from '$lib/server/releases';
import { parseDraftInput } from '$lib/server/validate';
import type { User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const r = parseDraftInput(await body(request));
	if (!r.ok) return invalid(r.errors);
	return withGitHub(async (gh) => ok(await createDraft(gh, r.value.branch, locals.user as User)));
};
