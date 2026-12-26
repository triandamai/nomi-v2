import { error, fail, type RequestEvent } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { read, send, type Sent } from '$lib/server/connections';
import { helpError, isHelpKind, type HelpThread } from '$lib/settings/help';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:help');
	const threads = await read<HelpThread[]>(event, '/api/help');
	if (!threads) error(503, { message: m.help_load_failed() });
	return { title: m.account_help(), v4: true, threads };
};

const field = async (event: RequestEvent, ...names: string[]) => {
	const form = await event.request.formData();
	return names.map((name) => String(form.get(name) ?? '').trim());
};
const answer = (sent: Sent<HelpThread>) => (sent.ok ? { id: sent.data.id } : fail(sent.status, { message: helpError(sent.status) }));

export const actions: Actions = {
	ask: async (event) => {
		const [kind, body, project] = await field(event, 'kind', 'body', 'project');
		if (!body || !isHelpKind(kind)) return fail(400, { message: helpError(400) });
		return answer(await send<HelpThread>(event, '/api/help', 'POST', { kind, body, ...(project && { project_id: project }) }));
	},
	reply: async (event) => {
		const [id, body] = await field(event, 'id', 'body');
		if (!body) return fail(400, { message: helpError(400) });
		return answer(await send<HelpThread>(event, `/api/help/${encodeURIComponent(id)}/replies`, 'POST', { body }));
	},
};
