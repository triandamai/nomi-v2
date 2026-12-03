import { fail } from '@sveltejs/kit';
import type { AdminPlan } from '$lib/admin/api';
import { planToInput } from '$lib/admin/plans';
import { act, field, getJson, mustLoad, refuse } from '$lib/server/admin';
import { m } from '$lib/paraglide/messages';
import type { Actions, PageServerLoad } from './$types';

/** The plans (plans: view): what each gives, its price, who is on it, which is the default. */
export const load: PageServerLoad = async (event) => ({ plans: mustLoad(await getJson<AdminPlan[]>(event, '/api/admin/plans')) });

export const actions: Actions = {
	/** The plan new people start on (plans: write). */
	makeDefault: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('makeDefault', m.admin_plan_required());
		return act(event, 'makeDefault', `/api/admin/plans/${encodeURIComponent(id)}/default`, 'PUT');
	},

	/** Enable or disable a plan (plans: write). Keeps its price and limits intact. */
	enable: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'id');
		if (!id) return refuse('enable', m.admin_plan_required());
		const isActive = form.get('is_active') === 'on';
		const list = await getJson<AdminPlan[]>(event, '/api/admin/plans');
		if (!list.ok) return fail(list.problem.status >= 400 ? list.problem.status : 500, { action: 'enable', ok: false as const, problem: list.problem });
		const plan = list.data.find((one) => one.id === id);
		if (!plan) return refuse('enable', m.admin_plan_missing());
		if (plan.is_default && !isActive) return refuse('enable', m.admin_plan_default_always_on());
		return act(event, 'enable', `/api/admin/plans/${encodeURIComponent(id)}`, 'PUT', planToInput(plan, { is_active: isActive }));
	},
};
