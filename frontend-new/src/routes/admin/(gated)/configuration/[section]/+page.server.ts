import { error, fail, redirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { Configuration, SharedDevRelayStatus, ShipyardBuilderStatus, TestResult } from '$lib/admin/api';
import { SECTION_NAME, TESTABLE, sectionLabel, sectionNameFromSlug, sectionSlug } from '$lib/admin/configuration';
import { getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const sectionName = sectionNameFromSlug(event.params.section);
	if (!sectionName) error(404, { message: m.admin_config_section_invalid() });

	const canonical = sectionSlug(sectionName);
	if (event.params.section !== canonical) {
		redirect(307, `/admin/configuration/${canonical}${event.url.search}`);
	}

	const [configuration, sharedDevRelay, shipyardBuilder] = await Promise.all([
		getJson<Configuration>(event, '/api/admin/configuration'),
		sectionName === 'relay' ? getJson<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev') : Promise.resolve(null),
		sectionName === 'build_runner' ? getJson<ShipyardBuilderStatus>(event, '/api/admin/configuration/build_runner/shipyard') : Promise.resolve(null),
	]);

	const loaded = mustLoad(configuration);
	if (!loaded.ok) {
		return {
			title: sectionLabel(sectionName).title,
			sectionName,
			configuration: loaded,
			section: null,
			sections: [] as string[],
			canManage: false,
			sharedDevRelay: null,
			shipyardBuilder: null,
		};
	}

	const section = loaded.data.sections.find((item) => item.name === sectionName);
	if (!section) error(404, { message: m.admin_config_section_invalid() });

	return {
		title: sectionLabel(section.name).title,
		sectionName: section.name,
		configuration: loaded,
		section,
		sections: loaded.data.sections.map((item) => item.name),
		canManage: loaded.data.can_manage,
		sharedDevRelay: sharedDevRelay?.ok ? sharedDevRelay.data : null,
		shipyardBuilder: shipyardBuilder?.ok ? shipyardBuilder.data : null,
	};
};

function sectionValues(form: FormData, routeSection: string | null): { section: string; values: Record<string, string> } | null {
	const raw = form.get('section');
	const section = typeof raw === 'string' && raw.length > 0 ? raw : (routeSection ?? '');
	if (!SECTION_NAME.test(section) || routeSection === null || section !== routeSection) return null;
	const values: Record<string, string> = {};
	for (const [key, value] of form) {
		if (key.startsWith('value_') && typeof value === 'string') {
			values[key.slice('value_'.length)] = value.trim();
		}
	}
	return { section, values };
}

const failed = (action: string, section: string, problem: { status: number; message: string }) =>
	fail(problem.status >= 400 ? problem.status : 500, { action, section, ok: false as const, problem });

export const actions: Actions = {
	save: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		const read = sectionValues(await event.request.formData(), routeSection);
		if (!read) return refuse('save', m.admin_config_section_invalid(), { section: routeSection ?? '' });
		const saved = await send(event, `/api/admin/configuration/${read.section}`, 'PUT', { values: read.values });
		if (!saved.ok) return failed('save', read.section, saved.problem);
		return { action: 'save', ok: true as const, data: { section: read.section } };
	},

	test: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		const read = sectionValues(await event.request.formData(), routeSection);
		if (!read || !TESTABLE.includes(read.section)) {
			return refuse('test', m.admin_config_section_invalid(), { section: read?.section ?? routeSection ?? '' });
		}
		const tested =
			read.section === 'storage' || read.section === 'hosting'
				? await send<TestResult>(event, `/api/admin/configuration/${read.section}/test`, 'POST', { values: read.values })
				: await send<TestResult>(event, `/api/admin/payment/${read.section}/test`, 'POST');
		if (!tested.ok) return failed('test', read.section, tested.problem);
		return { action: 'test', ok: true as const, data: { section: read.section, ...tested.data } };
	},

	provisionRelayDev: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		if (routeSection !== 'relay') {
			return refuse('provisionRelayDev', m.admin_config_section_invalid(), { section: routeSection ?? '' });
		}
		const provisioned = await send<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev/provision', 'POST');
		if (!provisioned.ok) return failed('provisionRelayDev', 'relay', provisioned.problem);
		return { action: 'provisionRelayDev', ok: true as const, data: { section: 'relay', status: provisioned.data } };
	},

	provisionShipyardBuilder: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		if (routeSection !== 'build_runner') {
			return refuse('provisionShipyardBuilder', m.admin_config_section_invalid(), { section: routeSection ?? '' });
		}
		const provisioned = await send<ShipyardBuilderStatus>(event, '/api/admin/configuration/build_runner/shipyard/provision', 'POST');
		if (!provisioned.ok) return failed('provisionShipyardBuilder', 'build_runner', provisioned.problem);
		return { action: 'provisionShipyardBuilder', ok: true as const, data: { section: 'build_runner', status: provisioned.data } };
	},
};
