import { error } from '@sveltejs/kit';
import { idParam, ok } from '$lib/server/api';
import { GoogleDriveError, trashDriveFile } from '$lib/server/google-drive';
import { deleteProjectFile, getProjectFileById } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const DELETE: RequestHandler = async ({ params, url, locals }) => {
	const fileId = idParam(params.fileId);
	const existing = await getProjectFileById(fileId);
	if (!existing) error(404, { message: 'File not found.' });

	const trashInDrive = url.searchParams.get('trashInDrive') === 'true';
	if (trashInDrive) {
		if (!existing.managedByPortal || !existing.driveFileId || existing.driveOwnerUserId !== locals.user!.id) {
			error(403, { message: 'Only the member who uploaded or created this file in Drive can move it to Drive trash.' });
		}
		try {
			await trashDriveFile(locals.user!.id, existing.driveFileId);
		} catch (e) {
			if (e instanceof GoogleDriveError) error(e.status, { message: e.message });
			throw e;
		}
	}

	await deleteProjectFile(fileId);
	return ok({ ok: true, trashedInDrive: trashInDrive });
};
