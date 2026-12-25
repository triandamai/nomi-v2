import { error, fail, type RequestEvent } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { Sent } from '$lib/server/connections';
import { addSkill, importSkill, loadSkills, openSkill, removeSkill, switchSkill } from '$lib/server/skills';
import { asLink, isLink, skillError } from '$lib/settings/skills';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:skills');
	const params = event.url.searchParams;
	const [skills, opened] = await Promise.all([loadSkills(event), openSkill(event, { id: params.get('skill'), slug: params.get('ready') })]);
	if (!skills) error(503, { message: m.skill_load_failed() });
	return { title: m.skill_title(), v4: true, ...skills, opened };
};

const field = async (event: RequestEvent, ...names: string[]) => {
	const form = await event.request.formData();
	return names.map((name) => String(form.get(name) ?? '').trim());
};
const answer = (sent: Sent<unknown>) => (sent.ok ? { ok: true } : fail(sent.status, { message: skillError(sent.code) }));

export const actions: Actions = {
	import: async (event) => {
		const [url] = await field(event, 'url');
		if (!isLink(url)) return fail(400, { message: m.skill_error_none() });
		const sent = await importSkill(event, asLink(url));
		return sent.ok ? { name: sent.data.name } : fail(sent.status, { message: skillError(sent.code) });
	},
	add: async (event) => answer(await addSkill(event, (await field(event, 'slug'))[0])),
	switch: async (event) => {
		const [id, on] = await field(event, 'id', 'on');
		return answer(await switchSkill(event, id, on === 'true'));
	},
	remove: async (event) => answer(await removeSkill(event, (await field(event, 'id'))[0])),
};
