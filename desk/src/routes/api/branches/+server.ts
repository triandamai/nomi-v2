import { body, invalid, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { createBranch, listBranchInfo } from '$lib/server/releases';
import { parseBranchInput } from '$lib/server/validate';
import type { User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = () => withGitHub(async (gh) => ok(await listBranchInfo(gh)));

export const POST: RequestHandler = async ({ request, locals }) => {
	const r = parseBranchInput(await body(request));
	if (!r.ok) return invalid(r.errors);
	return withGitHub(async (gh) => ok(await createBranch(gh, r.value.kind, r.value.version, r.value.source, locals.user as User)));
};
