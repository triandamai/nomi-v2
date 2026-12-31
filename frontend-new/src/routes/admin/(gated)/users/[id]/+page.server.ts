import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { AREAS, LEVELS, accessPayload, can, type Area, type Level } from '$lib/admin/access';
import type { AdminOrg, AdminPlan, AdminUserModel, AdminUserProject, Subscription, UserDetail, UserStorage } from '$lib/admin/api';
import { endOfDayUtc } from '$lib/admin/format';
import { act, field, getJson, mustLoad, refuse, type Loaded } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export type UserTab = 'overview' | 'projects' | 'models' | 'storage';

function parseTab(value: string | null): UserTab {
	if (value === 'projects' || value === 'models' || value === 'storage') return value;
	return 'overview';
}

export const load: PageServerLoad = async (event) => {
	const { access } = await event.parent();
	const id = event.params.id;
	const tab = parseTab(event.url.searchParams.get('tab'));
	const storageCategory = event.url.searchParams.get('category') ?? 'all';
	const storageProjectId = event.url.searchParams.get('project') ?? '';

	const storageParams = new URLSearchParams();
	if (storageCategory && storageCategory !== 'all') storageParams.set('category', storageCategory);
	if (storageProjectId) storageParams.set('project_id', storageProjectId);
	const storagePath = storageParams.size > 0 ? `/api/admin/users/${id}/storage?${storageParams}` : `/api/admin/users/${id}/storage`;

	const [person, orgs, subscription, plans, userProjects, userModels, userStorage] = await Promise.all([
		getJson<UserDetail>(event, `/api/admin/users/${id}`),
		tab === 'overview' && can(access, 'user', 'write') ? getJson<AdminOrg[]>(event, '/api/admin/orgs') : null,
		tab === 'overview' && can(access, 'plans', 'view') ? getJson<Subscription>(event, `/api/admin/users/${id}/subscription`) : null,
		tab === 'overview' && can(access, 'plans', 'write') ? getJson<AdminPlan[]>(event, '/api/admin/plans') : null,
		tab === 'projects' || tab === 'storage' ? getJson<{ projects: AdminUserProject[] }>(event, `/api/admin/users/${id}/projects`) : null,
		tab === 'models' ? getJson<{ models: AdminUserModel[] }>(event, `/api/admin/users/${id}/models`) : null,
		tab === 'storage' ? getJson<UserStorage>(event, storagePath) : null,
	]);

	if (!person.ok && person.problem.status === 404) error(404, { message: m.admin_user_missing() });

	const projects: Loaded<AdminUserProject[]> | null = userProjects
		? userProjects.ok
			? { ok: true, data: userProjects.data.projects }
			: userProjects
		: null;

	const models: Loaded<AdminUserModel[]> | null = userModels ? (userModels.ok ? { ok: true, data: userModels.data.models } : userModels) : null;

	return {
		title: person.ok ? person.data.email : m.admin_page_users(),
		tab,
		storageCategory,
		storageProjectId,
		person: mustLoad(person),
		orgs,
		subscription,
		plans,
		projects,
		models,
		storage: userStorage,
	};
};

const ROLES = ['owner', 'admin', 'member'];

function readRole(text: string): Partial<Record<Area, Level | null>> | null {
	let parsed: unknown;
	try {
		parsed = JSON.parse(text);
	} catch {
		return null;
	}
	if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return null;
	const role: Partial<Record<Area, Level | null>> = {};
	for (const [area, level] of Object.entries(parsed)) {
		if (!(AREAS as readonly string[]).includes(area)) return null;
		if (level !== null && !(LEVELS as readonly unknown[]).includes(level)) return null;
		role[area as Area] = level as Level | null;
	}
	return role;
}

export const actions: Actions = {
	profile: async (event) => {
		const form = await event.request.formData();
		return act(event, 'profile', `/api/admin/users/${event.params.id}/profile`, 'PUT', { display_name: field(form, 'display_name'), username: field(form, 'username') });
	},

	access: async (event) => {
		const role = readRole(field(await event.request.formData(), 'access'));
		if (!role) return refuse('access', m.admin_user_access_invalid());
		return act(event, 'access', `/api/admin/users/${event.params.id}/admin-access`, 'PUT', accessPayload(role));
	},

	addMembership: async (event) => {
		const form = await event.request.formData();
		const orgId = field(form, 'org_id');
		const role = field(form, 'role');
		if (!orgId) return refuse('addMembership', m.admin_user_workspace_required());
		if (!ROLES.includes(role)) return refuse('addMembership', m.admin_user_role_invalid());
		return act(event, 'addMembership', `/api/admin/users/${event.params.id}/memberships`, 'POST', { org_id: orgId, role });
	},

	removeMembership: async (event) => {
		const orgId = field(await event.request.formData(), 'org_id');
		if (!orgId) return refuse('removeMembership', m.admin_user_workspace_required());
		return act(event, 'removeMembership', `/api/admin/users/${event.params.id}/memberships/${encodeURIComponent(orgId)}`, 'DELETE');
	},

	subscription: async (event) => {
		const form = await event.request.formData();
		const planId = field(form, 'plan_id');
		const quota = field(form, 'quota_override').replace(/[\s,._]/g, '');
		const until = field(form, 'override_until');
		const note = field(form, 'note');
		if (!planId) return refuse('subscription', m.admin_user_plan_required());
		if (quota && !/^\d+$/.test(quota)) return refuse('subscription', m.admin_user_quota_invalid());
		const overrideUntil = until ? endOfDayUtc(until) : null;
		if (until && !overrideUntil) return refuse('subscription', m.admin_user_until_invalid());
		return act(event, 'subscription', `/api/admin/users/${event.params.id}/subscription`, 'PUT', {
			plan_id: planId,
			quota_override: quota ? Number(quota) : null,
			override_until: overrideUntil,
			note: note || null,
		});
	},

	revoke: async (event) => {
		const permissionId = field(await event.request.formData(), 'permission_id');
		if (!permissionId) return refuse('revoke', m.admin_user_grant_required());
		return act(event, 'revoke', `/api/admin/users/${event.params.id}/permissions/${encodeURIComponent(permissionId)}`, 'DELETE');
	},

	deleteModel: async (event) => {
		const modelId = field(await event.request.formData(), 'model_id');
		if (!modelId) return refuse('deleteModel', m.admin_user_model_required());
		return act(event, 'deleteModel', `/api/admin/users/${event.params.id}/models/${encodeURIComponent(modelId)}`, 'DELETE');
	},

	renameProject: async (event) => {
		const form = await event.request.formData();
		const projectId = field(form, 'project_id');
		const name = field(form, 'name');
		const description = field(form, 'description');
		if (!projectId) return refuse('renameProject', m.admin_user_project_required());
		if (!name || name.length > 120) return refuse('renameProject', m.admin_user_project_name_invalid());
		return act(event, 'renameProject', `/api/admin/projects/${encodeURIComponent(projectId)}`, 'PATCH', {
			name,
			description,
		});
	},

	deleteProject: async (event) => {
		const projectId = field(await event.request.formData(), 'project_id');
		if (!projectId) return refuse('deleteProject', m.admin_user_project_required());
		return act(event, 'deleteProject', `/api/admin/projects/${encodeURIComponent(projectId)}`, 'DELETE');
	},
};
