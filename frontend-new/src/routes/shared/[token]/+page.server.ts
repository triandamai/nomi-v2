import { error } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import { renderMarkdown } from '$lib/server/markdown';
import { getPlatformStatus } from '$lib/server/platform';
import { formatBytes, kindLabel, splitAttachments } from '$lib/chat/attachments';
import { looksLikePhone } from '$lib/phone';
import type { PageServerLoad } from './$types';

type SharedFileRow = {
	message_index: number;
	name: string;
	kind: string;
	size: number;
	pages?: number | null;
	made_by_crew: boolean;
	url?: string | null;
};

type SharedChat = {
	title: string | null;
	scope: 'chat' | 'reply';
	masked: boolean;
	expires_at: string | null;
	files_open?: boolean;
	files?: SharedFileRow[];
	shared_by?: string;
	own?: boolean;
	share_id?: string;
	session_id?: string;
	views?: number;
	messages: { sender: 'user' | 'assistant'; agent_display_name: string | null; content: string; created_at: string }[];
};

export type SharedMessageFile = {
	name: string;
	type: string;
	sizeLabel?: string;
	pages?: number;
	madeByCrew?: boolean;
	href?: string;
};

function fileIdFromApiUrl(url: string | null | undefined): string | null {
	if (!url) return null;
	const match = /\/files\/([^/?#]+)$/.exec(url);
	return match?.[1] ?? null;
}

export const load: PageServerLoad = async (event) => {
	const token = event.params.token;
	let response: Response;
	let status: Awaited<ReturnType<typeof getPlatformStatus>>;
	try {
		[response, status] = await Promise.all([
			apiFetch(event, `/api/shared/${encodeURIComponent(token)}`, undefined, { signedOut: 'return' }),
			getPlatformStatus(event.fetch),
		]);
	} catch {
		error(503, { message: 'unreachable' });
	}
	const waitlistActive = status.beta === 'closed';
	if (response.status === 404) return { state: 'gone' as const, waitlistActive };
	if (response.status === 401) return { state: 'signin' as const, waitlistActive };
	if (!response.ok) error(response.status >= 500 ? 503 : response.status, { message: 'shared_failed' });
	const shared = (await response.json()) as SharedChat;
	const filesOpen = Boolean(shared.files_open);
	const filesByMessage = new Map<number, SharedFileRow[]>();
	if (Array.isArray(shared.files)) {
		for (const file of shared.files) {
			const bucket = filesByMessage.get(file.message_index) ?? [];
			bucket.push(file);
			filesByMessage.set(file.message_index, bucket);
		}
	}
	const messages = await Promise.all(
		shared.messages.map(async (message, index) => {
			const { text, files: tagFiles } = splitAttachments(message.content);
			const backendFiles = filesByMessage.get(index) ?? [];
			let files: SharedMessageFile[];
			if (filesOpen && backendFiles.length > 0) {
				files = backendFiles.map((file) => {
					const fileId = fileIdFromApiUrl(file.url);
					return {
						name: file.name,
						type: kindLabel({ name: file.name, kind: file.kind }),
						...(file.size > 0 ? { sizeLabel: formatBytes(file.size) } : {}),
						...(typeof file.pages === 'number' && file.pages > 0 ? { pages: file.pages } : {}),
						...(file.made_by_crew ? { madeByCrew: true } : {}),
						...(fileId ? { href: `/shared/${encodeURIComponent(token)}/files/${encodeURIComponent(fileId)}` } : {}),
					};
				});
			} else if (!filesOpen && backendFiles.length > 0 && tagFiles.length === 0) {
				files = backendFiles.map((file) => ({
					name: file.name,
					type: kindLabel({ name: file.name, kind: file.kind }),
				}));
			} else {
				files = tagFiles.map((file) => ({ name: file.name, type: kindLabel(file) }));
			}
			return {
				sender: message.sender,
				by: message.agent_display_name,
				at: message.created_at,
				html: await renderMarkdown(text, { code: 'plain' }),
				files,
			};
		}),
	);
	const phone = looksLikePhone(event.request?.headers.get('user-agent') ?? '', event.request?.headers.get('sec-ch-ua-mobile'));
	const owner =
		shared.own && shared.share_id && shared.session_id
			? { shareId: shared.share_id, sessionId: shared.session_id, views: shared.views ?? 0 }
			: null;
	return {
		state: 'open' as const,
		waitlistActive,
		phone,
		token,
		chat: {
			title: shared.title,
			scope: shared.scope,
			masked: shared.masked,
			expiresAt: shared.expires_at,
			sharedBy: shared.shared_by ?? '',
			filesOpen,
			files: messages.some((message) => message.files.length > 0),
			owner,
			messages,
		},
	};
};
