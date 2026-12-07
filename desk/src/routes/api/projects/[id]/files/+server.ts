import { error, json } from '@sveltejs/kit';
import { detectFileKind } from '$lib/domain/projects';
import { body, idParam, invalid, me } from '$lib/server/api';
import { createGoogleWorkspaceFile, GoogleDriveError, uploadBufferToDrive } from '$lib/server/google-drive';
import { createProjectFile, getProjectById } from '$lib/server/projects-repo';
import { parseCreateDriveDoc, parseFileLink } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

const MAX_UPLOAD_BYTES = 25 * 1024 * 1024;

export const POST: RequestHandler = async ({ params, request, locals }) => {
	const projectId = idParam(params.id);
	const proj = await getProjectById(projectId);
	if (!proj) error(404, { message: 'Project not found.' });
	const user = locals.user!;

	const ct = request.headers.get('content-type') ?? '';
	if (ct.includes('multipart/form-data')) {
		const form = await request.formData();
		const file = form.get('file');
		if (!(file instanceof File) || file.size === 0) return invalid({ file: 'Choose a file to upload.' });
		if (file.size > MAX_UPLOAD_BYTES) return invalid({ file: 'File is larger than 25 MB. Upload directly in Drive and attach its link.' });
		const issueIdRaw = form.get('issueId');
		const issueId = issueIdRaw && Number(issueIdRaw) > 0 ? Number(issueIdRaw) : null;
		const shareWithTeam = form.get('shareWithTeam') !== 'false';
		try {
			const bytes = new Uint8Array(await file.arrayBuffer());
			const uploaded = await uploadBufferToDrive({
				userId: user.id,
				projectKey: proj.key,
				projectName: proj.name,
				filename: file.name,
				mimeType: file.type || 'application/octet-stream',
				bytes,
				shareWithTeam,
			});
			const record = await createProjectFile({
				projectId,
				issueId,
				title: file.name,
				url: uploaded.url,
				mimeType: uploaded.mimeType,
				fileKind: detectFileKind(uploaded.url, uploaded.mimeType),
				sizeBytes: uploaded.sizeBytes,
				driveFileId: uploaded.driveFileId,
				driveOwnerUserId: user.id,
				managedByPortal: true,
				addedBy: me(locals),
			});
			return json(record, { status: 201 });
		} catch (e) {
			if (e instanceof GoogleDriveError) error(e.status, { message: e.message });
			throw e;
		}
	}

	const raw = await body(request);
	if (raw.action === 'create_drive_doc') {
		const parsed = parseCreateDriveDoc(raw);
		if (!parsed.ok) return invalid(parsed.errors);
		try {
			const created = await createGoogleWorkspaceFile({
				userId: user.id,
				projectKey: proj.key,
				projectName: proj.name,
				title: parsed.data.title,
				kind: parsed.data.kind,
				shareWithTeam: parsed.data.shareWithTeam,
			});
			const record = await createProjectFile({
				projectId,
				issueId: parsed.data.issueId,
				title: parsed.data.title,
				url: created.url,
				mimeType: created.mimeType,
				fileKind: created.fileKind,
				driveFileId: created.driveFileId,
				driveOwnerUserId: user.id,
				managedByPortal: true,
				addedBy: me(locals),
			});
			return json(record, { status: 201 });
		} catch (e) {
			if (e instanceof GoogleDriveError) error(e.status, { message: e.message });
			throw e;
		}
	}

	const parsed = parseFileLink(raw);
	if (!parsed.ok) return invalid(parsed.errors);
	const record = await createProjectFile({
		projectId,
		issueId: parsed.data.issueId,
		title: parsed.data.title,
		url: parsed.data.url,
		mimeType: parsed.data.mimeType ?? '',
		fileKind: parsed.data.fileKind,
		addedBy: me(locals),
	});
	return json(record, { status: 201 });
};
