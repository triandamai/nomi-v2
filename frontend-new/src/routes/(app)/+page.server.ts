import { fail, redirect } from '@sveltejs/kit';
import type { ModelOptions, ProjectSummary, ShowcaseApp } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';
import { modelOptions } from '$lib/server/chat';
import { loadProjectSummaries, loadShowcase, onceWorkspaceChosen, remixShowcase } from '$lib/server/projects';
import type { Actions, PageServerLoad } from './$types';

export type HomeStream = {
	plans: boolean;
	projects: ProjectSummary[];
	models: ModelOptions;
	showcase: { items: ShowcaseApp[]; failed: boolean };
};

const EMPTY_STREAM: HomeStream = {
	plans: false,
	projects: [],
	models: { groups: [], current: null },
	showcase: { items: [], failed: false },
};

export const load: PageServerLoad = (event) => {
	event.depends('app:projects');
	const ready: Promise<HomeStream> = event.locals.accessToken
		? Promise.all([onceWorkspaceChosen(event.parent, () => loadProjectSummaries(event)), modelOptions(event), loadShowcase(event)])
				.then(([list, models, showcase]) => ({ plans: list?.new_build_order === 'build_first', projects: list?.projects ?? [], models, showcase }))
				.catch(() => ({ ...EMPTY_STREAM, showcase: { items: [], failed: true } }))
		: Promise.resolve(EMPTY_STREAM);
	return { v4: true as const, ready, prompt: (event.url.searchParams.get('q') ?? '').slice(0, 2000) };
};

export const actions: Actions = {
	remix: async (event) => {
		const form = await event.request.formData();
		const id = String(form.get('id') ?? '').trim();
		const orgId = String(form.get('org') ?? '').trim() || null;
		if (!id) return fail(400, { message: m.home_remix_failed() });
		const remixed = await remixShowcase(event, id, orgId);
		if (!remixed.ok) return fail(remixed.status >= 400 && remixed.status < 600 ? remixed.status : 502, { message: m.home_remix_failed_detail() });
		redirect(303, `/projects/${remixed.projectId}`);
	},
};
