import { body, idParam, invalid, ok } from '$lib/server/api';
import { releaseErrors } from '$lib/server/release-api';
import { deleteDraft, updateNotes } from '$lib/server/releases';
import { parseNotesInput } from '$lib/server/validate';
import type { User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const r = parseNotesInput(await body(request));
	if (!r.ok) return invalid(r.errors);
	return releaseErrors(async () => ok(await updateNotes(idParam(params.id), r.value.notes)));
};

export const DELETE: RequestHandler = ({ params, locals }) =>
	releaseErrors(async () => {
		await deleteDraft(idParam(params.id), locals.user as User);
		return ok();
	});
