import { isRedirect, json } from '@sveltejs/kit';
import { apiFetch, type ApiEvent } from './api';
import * as chat from './chat';
import { forgetMemory } from './memory';
import { addStudioFeedback, approveStudioVersion, editStudioBoard, loadStudio, publishStudioVersion, selectAndBuildStudioDirection, swapStudioPalette } from './designStudio';

// The chat page's own JSON endpoints (/chat/[id]/api/…, and POST /chat to start one): the page
// calls them with fetch, they call the backend as the person through `chat`. A sign-in that can't
// be renewed answers 401 `signed_out` rather than redirecting the fetch, so the page can keep the
// draft and say so (Session Expired); anything the backend refused comes back with its words.

type Body = Record<string, unknown>;

const bad = (error = 'bad_request') => json({ error }, { status: 400 });

async function read(request: Request): Promise<Body> {
	const parsed = await request.json().catch(() => null);
	return parsed && typeof parsed === 'object' && !Array.isArray(parsed) ? (parsed as Body) : {};
}

function answer<T>(outcome: chat.Outcome<T>): Response {
	if (outcome.ok) return json(outcome.data ?? null);
	return json({ error: outcome.message }, { status: outcome.status });
}

/** A sign-in that ran out is a 401 here; everything else is the handler's own answer. */
async function signedIn(run: () => Promise<Response>): Promise<Response> {
	try {
		return await run();
	} catch (error) {
		if (isRedirect(error)) return json({ error: 'signed_out' }, { status: 401 });
		throw error;
	}
}

const text = (value: unknown): value is string => typeof value === 'string';

function sendHow(body: Body): chat.SendHow {
	return {
		...((body.mode === 'build' || body.mode === 'plan') && { mode: body.mode }),
		...((body.when === 'next' || body.when === 'after') && { when: body.when }),
	};
}

const isAnswer = (value: unknown): value is chat.QuestionAnswer => {
	const one = value as { question_id?: unknown; values?: unknown } | null;
	return text(one?.question_id) && Array.isArray(one?.values) && one.values.every(text);
};

const EXPORT_FORMATS = new Set(['pdf', 'pptx', 'mp4', 'png']);

async function exportedFile(response: Response): Promise<Response> {
	if (!response.ok || !response.body) {
		const reason = (await response.text().catch(() => '')).trim();
		return json({ error: reason || 'export_failed' }, { status: response.ok ? 502 : response.status });
	}
	const headers = new Headers({ 'content-type': response.headers.get('content-type') ?? 'application/octet-stream', 'x-content-type-options': 'nosniff' });
	const disposition = response.headers.get('content-disposition');
	if (disposition) headers.set('content-disposition', disposition);
	return new Response(response.body, { headers });
}

function sessionChange(body: Body): chat.SessionChange | null {
	if (text(body.title)) return { title: body.title };
	if (typeof body.pinned === 'boolean') return { pinned: body.pinned };
	if ('in_project_id' in body && (body.in_project_id === null || text(body.in_project_id))) return { in_project_id: body.in_project_id };
	return null;
}

export function chatRequest(event: ApiEvent, sessionId: string, path: string[], request: Request): Promise<Response> {
	return signedIn(async () => {
		const method = request.method;
		if (path[0] === 'design') {
			if (method === 'GET' && path.length === 1) {
				const loaded = await loadStudio(event, sessionId);
				return loaded.studio ? json(loaded.studio) : json({ error: 'not_found' }, { status: loaded.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'feedback') {
				const body = await read(request);
				const outcome = await addStudioFeedback(event, sessionId, body);
				return outcome.ok ? json(outcome.data, { status: 201 }) : json({ error: outcome.message, message: outcome.message }, { status: outcome.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'approval') {
				const body = await read(request);
				if (typeof body.version !== 'number') return bad();
				const outcome = await approveStudioVersion(event, sessionId, body.version, text(body.note) ? body.note : null);
				return outcome.ok ? json(outcome.data, { status: 201 }) : json({ error: outcome.message, message: outcome.message }, { status: outcome.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'select-and-build') {
				const body = await read(request);
				if (typeof body.version !== 'number') return bad();
				const outcome = await selectAndBuildStudioDirection(event, sessionId, {
					version: body.version,
					direction_id: text(body.direction_id) ? body.direction_id : null,
					screen_id: text(body.screen_id) ? body.screen_id : null,
					note: text(body.note) ? body.note : null,
				});
				return outcome.ok ? json(outcome.data, { status: 201 }) : json({ error: outcome.message, message: outcome.message }, { status: outcome.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'swap-palette') {
				const body = await read(request);
				if (typeof body.version !== 'number') return bad();
				const outcome = await swapStudioPalette(event, sessionId, {
					version: body.version,
					palette_id: text(body.palette_id) ? body.palette_id : null,
					brand_kit_id: text(body.brand_kit_id) ? body.brand_kit_id : null,
					screen_id: text(body.screen_id) ? body.screen_id : null,
					palette: body.palette && typeof body.palette === 'object' ? (body.palette as Record<string, unknown>) : null,
				});
				return outcome.ok ? json(outcome.data, { status: 201 }) : json({ error: outcome.message, message: outcome.message }, { status: outcome.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'edit') {
				const body = await read(request);
				if (typeof body.version !== 'number' || !Array.isArray(body.edits)) return bad();
				const outcome = await editStudioBoard(event, sessionId, body.version, body.edits);
				return outcome.ok ? json(outcome.data, { status: 201 }) : json({ error: outcome.message, message: outcome.message }, { status: outcome.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'publish') {
				const body = await read(request);
				if (typeof body.version !== 'number') return bad();
				return answer(await publishStudioVersion(event, sessionId, body.version));
			}
			if (method === 'GET' && path.length === 4 && path[1] === 'versions' && path[3] === 'export') {
				const reqUrl = new URL(request.url);
				const format = reqUrl.searchParams.get('format') ?? '';
				if (!/^\d+$/.test(path[2]) || !EXPORT_FORMATS.has(format)) return bad();
				const forward = new URLSearchParams({ format });
				const target = reqUrl.searchParams.get('target')?.trim();
				const theme = reqUrl.searchParams.get('theme')?.trim();
				if (target) forward.set('target', target);
				if (theme) forward.set('theme', theme);
				return exportedFile(await apiFetch(event, `/api/sessions/${encodeURIComponent(sessionId)}/design/versions/${path[2]}/export?${forward.toString()}`, undefined, { file: true }));
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'stop') {
				const stopped = await apiFetch(event, `/api/sessions/${encodeURIComponent(sessionId)}/design/stop`, { method: 'POST' });
				return new Response(null, { status: stopped.status });
			}
			if (method === 'POST' && path.length === 2 && path[1] === 'refine') {
				const body = await read(request);
				if (!text(body.text) || !body.text.trim()) return bad();
				const sent = await chat.sendMessage(event, sessionId, body.text);
				return sent.ok ? json({ ok: true }, { status: 202 }) : json({ error: sent.message, message: sent.message }, { status: sent.status });
			}
			return json({ error: 'not_found' }, { status: 404 });
		}
		// Files the crew made in this chat (`make_file`): download, row/text preview, delete, and remake.
		if (path[0] === 'files' && path[1]) {
			const fileId = encodeURIComponent(path[1]);
			const base = `/api/sessions/${encodeURIComponent(sessionId)}/files/${fileId}`;
			if (method === 'GET' && path.length === 3 && path[2] === 'content') {
				const range = request.headers.get('range');
				const response = await apiFetch(event, `${base}/content`, range ? { headers: { range } } : undefined, { file: true });
				if (!response.ok) return json({ error: 'file_unavailable' }, { status: response.status });
				const headers = new Headers();
				for (const name of ['content-type', 'content-disposition', 'content-length', 'content-range', 'accept-ranges', 'cache-control', 'x-content-type-options']) {
					const value = response.headers.get(name);
					if (value) headers.set(name, value);
				}
				if (new URL(request.url).searchParams.has('download')) {
					const disposition = headers.get('content-disposition');
					if (disposition) headers.set('content-disposition', disposition.replace(/^inline/, 'attachment'));
				}
				return new Response(response.body, { status: response.status, headers });
			}
			if (method === 'GET' && path.length === 3 && path[2] === 'preview') {
				const rows = new URL(request.url).searchParams.get('rows');
				const suffix = rows && /^\d+$/.test(rows) ? `?rows=${rows}` : '';
				const response = await apiFetch(event, `${base}/preview${suffix}`);
				const data = await response.json().catch(() => null);
				return response.ok && data ? json(data) : json({ error: 'preview_failed' }, { status: response.ok ? 502 : response.status });
			}
			if (method === 'DELETE' && path.length === 2) {
				const response = await apiFetch(event, base, { method: 'DELETE' });
				const data = await response.json().catch(() => null);
				return response.ok && data ? json(data) : json({ error: 'delete_failed' }, { status: response.ok ? 502 : response.status });
			}
			if (method === 'POST' && path.length === 3 && path[2] === 'remake') {
				const response = await apiFetch(event, `${base}/remake`, { method: 'POST' });
				const data = await response.json().catch(() => null);
				return response.ok && data ? json(data, { status: 202 }) : json({ error: 'remake_failed' }, { status: response.ok ? 502 : response.status });
			}
			return json({ error: 'not_found' }, { status: 404 });
		}
		if (path[0] === 'plan' && path.length <= 2) {
			const body = await read(request);
			if (typeof body.version !== 'number') return bad();
			if (method === 'PATCH' && path.length === 1) {
				if (!text(body.title) || !body.parts || typeof body.parts !== 'object') return bad();
				return answer(await chat.editPlan(event, sessionId, { version: body.version, title: body.title, parts: body.parts }));
			}
			if (method === 'POST' && path[1] === 'build') {
				const built = await chat.buildPlan(event, sessionId, body.version);
				return built.ok ? json(built.data, { status: 202 }) : answer(built);
			}
			return json({ error: 'not_found' }, { status: 404 });
		}
		// A crew member's plans: agent-plans/:agentSession, running one: …/run, and a step: …/:plan/items/:index.
		if (path[0] === 'agent-plans' && path[1]) {
			if (method === 'GET' && path.length === 2) return answer(await chat.agentPlans(event, sessionId, path[1]));
			if (method === 'POST' && path.length === 3 && path[2] === 'run') {
				const { mode } = await read(request);
				if (mode !== 'run' && mode !== 'research') return bad();
				const ran = await chat.runPlan(event, sessionId, path[1], mode);
				return ran.ok ? json(ran.data, { status: 202 }) : json({ error: ran.message }, { status: ran.status });
			}
			if (method === 'PUT' && path.length === 5 && path[3] === 'items') {
				const index = Number(path[4]);
				const { done } = await read(request);
				if (!Number.isInteger(index) || index < 0 || typeof done !== 'boolean') return bad();
				return answer(await chat.setPlanItem(event, sessionId, path[1], path[2], index, done));
			}
			return json({ error: 'not_found' }, { status: 404 });
		}
		const [first, messageId, action] = path;
		const route = `${method} ${first ?? ''}${messageId ? '/:id' : ''}${action ? `/${action}` : ''}`;
		switch (route) {
			case 'GET messages': {
				const page = await chat.messagePage(event, sessionId, new URL(request.url).searchParams.get('before'));
				return page.messages ? json({ messages: page.messages, hasOlder: page.hasOlder }) : json({ error: 'not_found' }, { status: page.status });
			}
			case 'POST messages': {
				const body = await read(request);
				return text(body.text) ? answer(await chat.sendMessage(event, sessionId, body.text, sendHow(body))) : bad();
			}
			case 'POST messages/:id/answers': {
				const { answers } = await read(request);
				if (!Array.isArray(answers) || answers.length === 0 || !answers.every(isAnswer)) return bad();
				return answer(await chat.answerQuestions(event, sessionId, messageId, answers));
			}
			case 'GET agent-status':
				return answer(await chat.agentStatus(event, sessionId));
			case 'GET messages/:id':
				return answer(await chat.message(event, sessionId, messageId));
			case 'GET messages/:id/delete':
				return answer(await chat.deletePreview(event, sessionId, messageId));
			case 'DELETE messages/:id':
				return answer(await chat.deleteMessage(event, sessionId, messageId));
			case 'PATCH messages/:id': {
				const body = await read(request);
				return text(body.text) ? answer(await chat.editMessage(event, sessionId, messageId, body.text)) : bad();
			}
			case 'POST messages/:id/regenerate': {
				const { style = 'again' } = await read(request);
				return chat.isStyle(style) ? answer(await chat.regenerate(event, sessionId, messageId, style)) : bad();
			}
			case 'POST messages/:id/retry':
				return answer(await chat.retryRun(event, sessionId, messageId));
			case 'GET messages/:id/versions':
				return answer(await chat.messageVersions(event, sessionId, messageId));
			case 'PUT messages/:id/feedback': {
				const body = await read(request);
				if (body.rating !== 'up' && body.rating !== 'down') return bad();
				const reasons = Array.isArray(body.reasons) ? body.reasons.filter(text) : [];
				return answer(await chat.setFeedback(event, sessionId, messageId, { rating: body.rating, reasons, note: text(body.note) ? body.note : '', includeChat: body.includeChat === true }));
			}
			case 'DELETE messages/:id/feedback':
				return answer(await chat.setFeedback(event, sessionId, messageId, { rating: null }));
			case 'PATCH session': {
				const change = sessionChange(await read(request));
				return change ? answer(await chat.updateSession(event, sessionId, change)) : bad();
			}
			case 'DELETE memory/:id': {
				// A reply's "Saved to memory" Undo (Crew, memory & connections crHO0) forgets that memory.
				const done = await forgetMemory(event, messageId);
				return done.ok ? json(null) : json({ error: done.message }, { status: done.status });
			}
						case 'DELETE session':
				return answer(await chat.deleteSession(event, sessionId));
			case 'PUT thinking': {
				const { level } = await read(request);
				return chat.isThinkingLevel(level) ? answer(await chat.setThinkingLevel(event, sessionId, level)) : bad();
			}
			case 'PUT model': {
				const { key } = await read(request);
				return text(key) && /^(admin|conn):/.test(key) ? answer(await chat.setSessionModel(event, sessionId, key)) : bad();
			}
			case 'PUT messages/:id/approval': {
				const { decision, remember } = await read(request);
				return decision === 'approve' || decision === 'deny' ? answer(await chat.resolveApproval(event, sessionId, messageId, decision, remember === true)) : bad();
			}
			case 'POST reminders/:id': {
				const { action: what, minutes } = await read(request);
				if (what !== 'done' && what !== 'snooze') return bad();
				return answer(await chat.reminderAction(event, messageId, what, typeof minutes === 'number' ? minutes : undefined));
			}
			case 'POST share': {
				const settings = chat.shareSettings(await read(request));
				return settings ? answer(await chat.shareChat(event, sessionId, settings)) : bad();
			}
			case 'PUT share/:id': {
				const settings = chat.shareSettings(await read(request));
				return settings ? answer(await chat.updateShare(event, sessionId, messageId, settings)) : bad();
			}
			case 'DELETE share/:id':
				return answer(await chat.revokeShare(event, sessionId, messageId));
			default:
				return json({ error: 'not_found' }, { status: 404 });
		}
	});
}

/** POST /chat: a new chat with its first message (Home, and /chat/new). */
export function startRequest(event: ApiEvent, request: Request): Promise<Response> {
	return signedIn(async () => {
		const body = await read(request);
		if (!text(body.text) || !body.text.trim()) return bad();
		return answer(await chat.startChat(event, { text: body.text, model: text(body.model) ? body.model : undefined, thinking: text(body.thinking) ? body.thinking : undefined }));
	});
}
