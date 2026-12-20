import { fail, redirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import type { RenderedMessage } from '$lib/adapters/api';
import * as chat from '$lib/server/chat';
import { getAccess, getPlatformStatus } from '$lib/server/platform';
import { demoStatus, demoUsage, startVisit, whoIsHere, type VisitProblem } from '$lib/server/playground';
import { sealPreview } from '$lib/server/previewGrant';
import { startProject, tellKoda } from '$lib/server/projects';
import { loadDeploy, loadProject, publish } from '$lib/server/workspace';
import type { PageSeo } from '$lib/seo/seo';
import type { Actions, PageServerLoad } from './$types';

const PROMPT_LIMIT = 4000;

export type PlayProblem = VisitProblem | 'empty' | 'send_failed' | 'publish_failed';

const usedUp = (messages: RenderedMessage[]) =>
	messages.at(-1)?.content_blocks?.some((block) => block.kind === 'run_failed' && block.failure_kind === 'playground_used_up') ?? false;

export const load: PageServerLoad = async (event) => {
	event.depends('play:page');
	if (event.locals.accessToken && (await getAccess(event))?.blocked) redirect(303, '/beta-closed');
	const [status, who, platform] = await Promise.all([demoStatus(event.fetch), whoIsHere(event), getPlatformStatus(event.fetch)]);
	if (who.kind === 'member') redirect(303, '/chat/new');
	const seo: PageSeo = { title: m.play_title(), description: m.play_description(), robots: 'index' };
	const base = { status, launchDate: platform.launchDate, waitlistOpen: platform.open, closedMessage: platform.closedMessage, seo };
	if (who.kind !== 'visitor' || !who.projectId) return { ...base, build: null };

	const loaded = await loadProject(event, who.projectId);
	if (!loaded.project) return { ...base, build: null };
	const project = loaded.project;
	const [page, deploy, usage] = await Promise.all([chat.messagePage(event, project.session_id), loadDeploy(event, project.id), demoUsage(event)]);
	const messages = page.messages ?? [];
	const token = event.locals.accessToken;
	const preview = token && project.files.some((file) => file.path === 'index.html') ? `/projects/${project.id}/preview/~${sealPreview(project.id, token)}/` : null;
	const latest = deploy?.publishes[0] ?? null;
	return {
		...base,
		build: {
			id: project.id,
			name: project.name,
			sessionId: project.session_id,
			filesVersion: project.files_version,
			messages,
			usedUp: usedUp(messages),
			usage,
			preview,
			live: deploy?.url ?? loaded.live?.url ?? null,
			canPublish: deploy?.available ?? false,
			publishing: latest?.status === 'running',
			publishError: latest?.status === 'failed' ? (latest.failure?.message ?? latest.error ?? '') : null,
		},
	};
};

const prompt = async (request: Request) => String((await request.formData()).get('prompt') ?? '').trim().slice(0, PROMPT_LIMIT);

const refuse = (status: number, problem: PlayProblem, prompt = '') => fail(status, { problem, prompt });

export const actions: Actions = {
	start: async (event) => {
		const text = await prompt(event.request);
		if (!text) return refuse(400, 'empty');
		const who = await whoIsHere(event);
		if (who.kind === 'member') redirect(303, '/chat/new');
		if (who.kind === 'visitor' && who.projectId) redirect(303, '/play');
		if (who.kind === 'none') {
			const visit = await startVisit(event, event.getClientAddress(), getLocale());
			if (!visit.ok) return refuse(visit.problem === 'rate_limited' ? 429 : visit.problem === 'full' ? 409 : 503, visit.problem, text);
		}
		const started = await startProject(event, null, text);
		if (!started.ok) return refuse(started.status === 402 ? 409 : 502, 'failed', text);
		redirect(303, '/play');
	},
	send: async (event) => {
		const text = await prompt(event.request);
		if (!text) return refuse(400, 'empty');
		const who = await whoIsHere(event);
		if (who.kind !== 'visitor' || !who.projectId) redirect(303, '/play');
		const loaded = await loadProject(event, who.projectId);
		if (!loaded.project) redirect(303, '/play');
		const sent = await tellKoda(event, loaded.project.session_id, text);
		return sent.ok ? { sent: true } : refuse(sent.status === 503 ? 503 : 502, 'send_failed', text);
	},
	publish: async (event) => {
		const who = await whoIsHere(event);
		if (who.kind !== 'visitor' || !who.projectId) redirect(303, '/play');
		const sent = await publish(event, who.projectId);
		return sent.ok ? { publishing: true } : fail(sent.status, { problem: 'publish_failed' as PlayProblem, message: sent.message });
	},
};
