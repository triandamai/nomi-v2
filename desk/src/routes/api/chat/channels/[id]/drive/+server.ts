import { error, json } from '@sveltejs/kit';
import { detectFileKind } from '$lib/domain/projects';
import { idParam, me } from '$lib/server/api';
import { ChatError, ensureChannelAccess } from '$lib/server/chat-repo';
import { createGoogleWorkspaceFile, GoogleDriveError, uploadBufferToDrive } from '$lib/server/google-drive';
import { createProjectFile } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

const MAX_DRIVE_UPLOAD_BYTES = 25 * 1024 * 1024;

export const POST: RequestHandler = async ({ locals, params, request }) => {
	const user = locals.user;
	const memberId = me(locals);
	if (!user || !memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);

	let ch: Awaited<ReturnType<typeof ensureChannelAccess>>;
	try {
		ch = await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}

	const folderKey = 'CHAT';
	const folderName = ch.name ? `#${ch.name}` : `DM-${ch.id}`;
	const ct = request.headers.get('content-type') ?? '';

	try {
		if (ct.includes('application/json')) {
			const raw = (await request.json().catch(() => ({}))) as { kind?: 'gdoc' | 'gsheet' | 'gslide'; title?: string };
			const kind = raw.kind;
			const title = (raw.title ?? '').trim() || `Untitled ${kind === 'gsheet' ? 'Sheet' : kind === 'gslide' ? 'Deck' : 'Doc'}`;
			if (kind !== 'gdoc' && kind !== 'gsheet' && kind !== 'gslide') {
				error(400, { message: 'Invalid Google Workspace document type.' });
			}
			const created = await createGoogleWorkspaceFile({
				userId: user.id,
				projectKey: folderKey,
				projectName: folderName,
				title,
				kind,
			});

			let projectFileId: number | null = null;
			if (ch.projectId) {
				const pf = await createProjectFile({
					projectId: ch.projectId,
					issueId: null,
					title,
					url: created.url,
					mimeType: created.mimeType,
					fileKind: created.fileKind,
					sizeBytes: null,
					driveFileId: created.driveFileId,
					driveOwnerUserId: user.id,
					managedByPortal: true,
					addedBy: memberId,
				});
				projectFileId = pf.id;
			}

			return json(
				{
					attachment: {
						mediaId: null,
						projectFileId,
						title,
						url: created.url,
						mimeType: created.mimeType,
						fileKind: created.fileKind,
						sizeBytes: null,
						driveFileId: created.driveFileId,
					},
				},
				{ status: 201 },
			);
		}

		const form = await request.formData();
		const file = form.get('file');
		if (!(file instanceof File)) error(400, { message: 'Missing file.' });
		if (file.size > MAX_DRIVE_UPLOAD_BYTES) error(413, { message: 'File exceeds the 25 MB upload limit.' });

		const bytes = new Uint8Array(await file.arrayBuffer());
		const uploaded = await uploadBufferToDrive({
			userId: user.id,
			projectKey: folderKey,
			projectName: folderName,
			filename: file.name || 'attachment',
			mimeType: file.type || 'application/octet-stream',
			bytes,
		});
		const fileKind = detectFileKind(uploaded.url, uploaded.mimeType);

		let projectFileId: number | null = null;
		if (ch.projectId) {
			const pf = await createProjectFile({
				projectId: ch.projectId,
				issueId: null,
				title: file.name || 'attachment',
				url: uploaded.url,
				mimeType: uploaded.mimeType,
				fileKind,
				sizeBytes: uploaded.sizeBytes,
				driveFileId: uploaded.driveFileId,
				driveOwnerUserId: user.id,
				managedByPortal: true,
				addedBy: memberId,
			});
			projectFileId = pf.id;
		}

		return json(
			{
				attachment: {
					mediaId: null,
					projectFileId,
					title: file.name || 'attachment',
					url: uploaded.url,
					mimeType: uploaded.mimeType,
					fileKind,
					sizeBytes: uploaded.sizeBytes,
					driveFileId: uploaded.driveFileId,
				},
			},
			{ status: 201 },
		);
	} catch (e) {
		if (e instanceof GoogleDriveError) error(e.status, { message: e.message });
		throw e;
	}
};
