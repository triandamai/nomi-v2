import { error, fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { crewMeta } from '$lib/settings/crew';
import { changeMember, loadCrew, openMember, removeMember, restorePersonality, setHow, setUse } from '$lib/server/crew';
import type { Sent } from '$lib/server/connections';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:crew');
	const [data, opened] = await Promise.all([loadCrew(event), openMember(event, event.url.searchParams.get('member'))]);
	if (!data.members) error(503, { message: m.crew_load_failed() });
	return { title: m.settings_crew(), v4: true, meta: crewMeta(data.members), ...data, members: data.members, opened };
};

const EDITS = ['name', 'role', 'shape', 'tone', 'memory'];
const answer = (sent: Sent<unknown>) => (sent.ok ? { ok: true } : fail(sent.status, { message: sent.status < 500 && sent.message ? sent.message : m.action_failed() }));

export const actions: Actions = {
	restore: async (event) => {
		const version = Number((await event.request.formData()).get('version'));
		if (!Number.isInteger(version) || version < 1) return fail(400, { message: m.action_failed() });
		const sent = await restorePersonality(event, version);
		return sent.ok ? { restored: version } : fail(sent.status, { message: sent.status === 404 ? m.crew_version_gone() : sent.message || m.action_failed() });
	},
	change: async (event) => {
		const form = await event.request.formData();
		const change: Record<string, string | boolean> = {};
		for (const key of EDITS) if (form.has(key)) change[key] = String(form.get(key)).trim();
		if (form.has('enabled')) change.enabled = form.get('enabled') === 'true';
		return answer(await changeMember(event, String(form.get('type')), change));
	},
	how: async (event) => {
		const form = await event.request.formData();
		return answer(await setHow(event, String(form.get('type')), String(form.get('text') ?? '').trim()));
	},
	use: async (event) => {
		const form = await event.request.formData();
		return answer(await setUse(event, String(form.get('type')), { kind: String(form.get('kind')), key: String(form.get('key')), on: form.get('on') === 'true' }));
	},
	remove: async (event) => answer(await removeMember(event, String((await event.request.formData()).get('type')))),
};
