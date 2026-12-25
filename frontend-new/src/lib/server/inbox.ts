import { isRedirect } from '@sveltejs/kit';
import type { EmailPreferences, InboxRequests, NotificationItem, NotificationPage } from '$lib/adapters/api';
import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';
import type { Outcome } from './chat';

export const MAX_PAGES = 10;

export type InboxData = {
	notifications: NotificationItem[];
	counts: { all: number; unread: number };
	pages: number;
	shown: number;
	requests: InboxRequests | null;
};

/** A backend that can't be reached answers like one that's down. */
export async function call(event: ApiEvent, path: string, init?: RequestInit): Promise<Response> {
	try {
		return await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

export async function read<T>(event: ApiEvent, path: string): Promise<T | null> {
	const response = await call(event, path);
	return response.ok ? ((await response.json()) as T) : null;
}

async function send<T>(event: ApiEvent, path: string, method: string, body?: unknown, parse = false): Promise<Outcome<T>> {
	const response = await call(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
	if (!response.ok) return { ok: false, status: response.status, message: (await readApiError(response)).message };
	return { ok: true, data: (parse ? await response.json() : undefined) as T };
}

export async function loadInbox(event: ApiEvent, shown = 1): Promise<InboxData | null> {
	const pages = Math.min(Math.max(1, Math.floor(shown)), MAX_PAGES);
	const [unread, requests, ...all] = await Promise.all([
		read<NotificationPage>(event, '/api/notifications?filter=unread'),
		read<InboxRequests>(event, '/api/inbox/requests'),
		...Array.from({ length: pages }, (_, index) => read<NotificationPage>(event, `/api/notifications?page=${index + 1}`)),
	]);
	if (!unread || all.some((page) => !page)) return null;
	const first = all[0]!;
	return {
		notifications: [unread, ...all].flatMap((page) => page!.items),
		counts: { all: first.counts.all, unread: first.counts.unread },
		pages: first.pages,
		shown: pages,
		requests,
	};
}

export const markRead = (event: ApiEvent, id: string) => send<void>(event, `/api/notifications/${encodeURIComponent(id)}/read`, 'POST');

export const markAllRead = (event: ApiEvent) => send<void>(event, '/api/notifications/read-all', 'POST');

export const savePreferences = (event: ApiEvent, preferences: EmailPreferences) =>
	send<EmailPreferences>(event, '/api/notifications/preferences', 'PUT', preferences, true);

const id = encodeURIComponent;

const approval = (sessionId: string, messageId: string) => `/api/sessions/${id(sessionId)}/messages/${id(messageId)}/approval`;

export const decideApproval = (event: ApiEvent, sessionId: string, messageId: string, decision: 'approve' | 'deny') =>
	send<void>(event, approval(sessionId, messageId), 'PUT', { decision, remember: false });

export const undoDeny = (event: ApiEvent, sessionId: string, messageId: string) => send<void>(event, `${approval(sessionId, messageId)}/undo`, 'POST');

export const answerInvite = (event: ApiEvent, code: string, answer: 'accept' | 'decline') =>
	send<{ org_id: string; project_session_id?: string } | undefined>(event, `/api/invites/${id(code)}/${answer}`, 'POST', undefined, answer === 'accept');

export const answerMove = (event: ApiEvent, requestId: string, answer: 'approve' | 'decline') => send<void>(event, `/api/transfer-requests/${id(requestId)}/${answer}`, 'POST');

export const answerPublish = (event: ApiEvent, projectId: string, requestId: string, action: 'approve' | 'decline') =>
	send<void>(event, `/api/projects/${id(projectId)}/deploy/requests/${id(requestId)}`, 'POST', { action });
