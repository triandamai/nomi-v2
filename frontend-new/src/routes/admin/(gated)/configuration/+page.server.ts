import { fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { Configuration, SharedDevRelayStatus, ShipyardBuilderStatus, TestResult } from '$lib/admin/api';
import { getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [configuration, sharedDevRelay, shipyardBuilder] = await Promise.all([
		getJson<Configuration>(event, '/api/admin/configuration'),
		getJson<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev'),
		getJson<ShipyardBuilderStatus>(event, '/api/admin/configuration/build_runner/shipyard'),
	]);
	return {
		configuration: mustLoad(configuration),
		sharedDevRelay: sharedDevRelay.ok ? sharedDevRelay.data : null,
		shipyardBuilder: shipyardBuilder.ok ? shipyardBuilder.data : null,
	};
};

/** A section's name, as the backend names them (lower case, underscores). */
const SECTION = /^[a-z][a-z_]{0,31}$/;

/** The section and its `value_<field>` fields from the form; an empty value goes back to the environment. */
function sectionValues(form: FormData): { section: string; values: Record<string, string> } | null {
	const section = String(form.get('section') ?? '');
	if (!SECTION.test(section)) return null;
	const values: Record<string, string> = {};
	for (const [key, value] of form) if (key.startsWith('value_') && typeof value === 'string') values[key.slice('value_'.length)] = value.trim();
	return { section, values };
}

const failed = (action: string, section: string, problem: { status: number; message: string }) => fail(problem.status >= 400 ? problem.status : 500, { action, section, ok: false as const, problem });

export const actions: Actions = {
	save: async (event) => {
		const read = sectionValues(await event.request.formData());
		if (!read) return refuse('save', m.admin_config_section_invalid(), { section: '' });
		const saved = await send(event, `/api/admin/configuration/${read.section}`, 'PUT', { values: read.values });
		if (!saved.ok) return failed('save', read.section, saved.problem);
		return { action: 'save', ok: true as const, data: { section: read.section } };
	},

	test: async (event) => {
		const read = sectionValues(await event.request.formData());
		if (read?.section !== 'storage' && read?.section !== 'hosting' && read?.section !== 'xendit' && read?.section !== 'doku') {
			return refuse('test', m.admin_config_section_invalid(), { section: read?.section ?? '' });
		}
		const tested =
			read.section === 'storage' || read.section === 'hosting'
				? await send<TestResult>(event, `/api/admin/configuration/${read.section}/test`, 'POST', { values: read.values })
				: await send<TestResult>(event, `/api/admin/payment/${read.section}/test`, 'POST');
		if (!tested.ok) return failed('test', read.section, tested.problem);
		return { action: 'test', ok: true as const, data: { section: read.section, ...tested.data } };
	},

	provisionRelayDev: async (event) => {
		const provisioned = await send<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev/provision', 'POST');
		if (!provisioned.ok) return failed('provisionRelayDev', 'relay', provisioned.problem);
		return { action: 'provisionRelayDev', ok: true as const, data: { section: 'relay', status: provisioned.data } };
	},

	provisionShipyardBuilder: async (event) => {
		const provisioned = await send<ShipyardBuilderStatus>(event, '/api/admin/configuration/build_runner/shipyard/provision', 'POST');
		if (!provisioned.ok) return failed('provisionShipyardBuilder', 'build_runner', provisioned.problem);
		return { action: 'provisionShipyardBuilder', ok: true as const, data: { section: 'build_runner', status: provisioned.data } };
	},
};
