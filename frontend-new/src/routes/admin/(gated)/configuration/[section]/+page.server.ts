import { error, fail, redirect, type RequestEvent } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { AdminProject, AppDatabase, AppOperations, Configuration, DatabaseProject, SharedDevRelayStatus, ShipyardBuilderStatus, TestResult } from '$lib/admin/api';
import { SECTION_NAME, TESTABLE, sectionLabel, sectionNameFromSlug, sectionSlug } from '$lib/admin/configuration';
import { field, getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

const PROJECT_ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;
const ENVIRONMENT = /^[a-z0-9]([a-z0-9-]{0,38}[a-z0-9])?$/;

async function loadAppDatabases(event: Parameters<PageServerLoad>[0]) {
	const [databases, projects] = await Promise.all([
		getJson<{ databases: AppDatabase[] }>(event, '/api/admin/databases'),
		getJson<{ projects: AdminProject[] }>(event, '/api/admin/projects'),
	]);
	return {
		appDatabases: databases.ok ? { ok: true as const, data: databases.data.databases } : databases,
		databaseProjects: projects.ok
			? projects.data.projects.map(({ id, name, owner_email }): DatabaseProject => ({ id, name, owner: owner_email }))
			: null,
	};
}

export const load: PageServerLoad = async (event) => {
	const sectionName = sectionNameFromSlug(event.params.section);
	if (!sectionName) error(404, { message: m.admin_config_section_invalid() });

	const canonical = sectionSlug(sectionName);
	if (event.params.section !== canonical) {
		redirect(307, `/admin/configuration/${canonical}${event.url.search}`);
	}

	const [configuration, sharedDevRelay, shipyardBuilder, databases, appOperations] = await Promise.all([
		getJson<Configuration>(event, '/api/admin/configuration'),
		sectionName === 'relay' ? getJson<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev') : Promise.resolve(null),
		sectionName === 'build_runner' ? getJson<ShipyardBuilderStatus>(event, '/api/admin/configuration/build_runner/shipyard') : Promise.resolve(null),
		sectionName === 'sumopod' ? loadAppDatabases(event) : Promise.resolve(undefined),
		sectionName === 'hosting' ? getJson<AppOperations>(event, '/api/admin/app-operations') : Promise.resolve(undefined),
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
		...databases,
		...(appOperations && { appOperations }),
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

async function databasePlace(event: RequestEvent) {
	const section = sectionNameFromSlug(event.params.section ?? '') ?? '';
	if (section !== 'sumopod') return { ok: false as const, section, message: m.admin_config_section_invalid() };
	const form = await event.request.formData();
	const project = field(form, 'project_id');
	const environment = field(form, 'environment');
	if (!PROJECT_ID.test(project)) return { ok: false as const, section, message: m.admin_app_databases_pick_project() };
	if (!ENVIRONMENT.test(environment)) return { ok: false as const, section, message: m.admin_app_databases_bad_environment() };
	return { ok: true as const, form, path: `/api/admin/projects/${project}/databases/${environment}` };
}

export const actions: Actions = {
	save: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		const form = await event.request.formData();
		const read = sectionValues(form, routeSection);
		const part = field(form, 'part');
		if (!read) return refuse('save', m.admin_config_section_invalid(), { section: routeSection ?? '' });
		const saved = await send(event, `/api/admin/configuration/${read.section}`, 'PUT', { values: read.values });
		if (!saved.ok) return fail(saved.problem.status >= 400 ? saved.problem.status : 500, { action: 'save', section: read.section, part, ok: false as const, problem: saved.problem });
		return { action: 'save', ok: true as const, data: { section: read.section, ...(part && { part }) } };
	},

	test: async (event) => {
		const routeSection = sectionNameFromSlug(event.params.section);
		const read = sectionValues(await event.request.formData(), routeSection);
		if (!read || !TESTABLE.includes(read.section)) {
			return refuse('test', m.admin_config_section_invalid(), { section: read?.section ?? routeSection ?? '' });
		}
		const tested =
			read.section === 'storage' || read.section === 'hosting' || read.section === 'sandbox'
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

	registerDatabase: async (event) => {
		const at = await databasePlace(event);
		if (!at.ok) return refuse('registerDatabase', at.message, { section: at.section });
		const resource = field(at.form, 'resource');
		const pooler_url = field(at.form, 'pooler_url');
		const direct_url = field(at.form, 'direct_url');
		if (!resource || !pooler_url || !direct_url) {
			return refuse('registerDatabase', m.admin_app_databases_incomplete(), { section: 'sumopod' });
		}
		const saved = await send<AppDatabase>(event, at.path, 'PUT', { resource, pooler_url, direct_url });
		if (!saved.ok) return failed('registerDatabase', 'sumopod', saved.problem);
		return { action: 'registerDatabase', ok: true as const, data: { section: 'sumopod', project: saved.data.project_name } };
	},

	databasesDeleted: async (event) => {
		const section = sectionNameFromSlug(event.params.section) ?? '';
		const project = field(await event.request.formData(), 'project_id');
		if (section !== 'hosting' || !PROJECT_ID.test(project)) return refuse('databasesDeleted', m.admin_config_section_invalid(), { section });
		const recorded = await send(event, `/api/admin/app-operations/databases/${project}`, 'DELETE');
		if (!recorded.ok) return failed('databasesDeleted', 'hosting', recorded.problem);
		return { action: 'databasesDeleted', ok: true as const, data: { section: 'hosting' } };
	},

	forgetDatabase: async (event) => {
		const at = await databasePlace(event);
		if (!at.ok) return refuse('forgetDatabase', at.message, { section: at.section });
		const gone = await send(event, at.path, 'DELETE');
		if (!gone.ok) return failed('forgetDatabase', 'sumopod', gone.problem);
		return { action: 'forgetDatabase', ok: true as const, data: { section: 'sumopod' } };
	},
};
