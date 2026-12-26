import { fail, redirect, type RequestEvent } from '@sveltejs/kit';
import { withRedirect } from '$lib/auth/redirects';
import { m } from '$lib/paraglide/messages';
import { apiFetch } from '$lib/server/api';
import { acceptLegal, loadLegalStatus } from '$lib/server/legal';
import { NAME_STEP, completeOnboarding, loadOnboarding, reachStep } from '$lib/server/onboarding';
import { getAccess } from '$lib/server/platform';
import { safeRedirect } from '$lib/server/signIn';
import type { Actions, PageServerLoad } from './$types';

export type Step = 'consent' | 'name';
export type StepFailure = { step: Step; fields: Record<string, 'required'>; values: Record<string, string>; failed: boolean };

const target = (event: RequestEvent) => safeRedirect(event.url.searchParams.get('redirect_to'));

const refuse = (status: number, step: Step, { fields = {}, values = {} }: Partial<StepFailure> = {}) =>
	fail(status, { step, fields, values, failed: Object.keys(fields).length === 0 } satisfies StepFailure);

async function savedName(event: RequestEvent): Promise<string> {
	const response = await apiFetch(event, '/api/profile').catch(() => null);
	const profile = response?.ok ? ((await response.json().catch(() => null)) as { display_name?: string | null } | null) : null;
	return profile?.display_name ?? '';
}

const finished = async (event: RequestEvent) => {
	const done = await completeOnboarding(event);
	return done.ok || done.code === 'onboarding_completed' ? null : done;
};

export const load: PageServerLoad = async (event) => {
	if (!event.locals.accessToken) redirect(303, withRedirect('/sign-in', `${event.url.pathname}${event.url.search}`));
	const [access, onboarding, legal, name] = await Promise.all([getAccess(event), loadOnboarding(event), loadLegalStatus(event), savedName(event)]);
	if (access?.blocked) redirect(303, '/beta-closed');
	if (!onboarding?.needed) redirect(303, target(event));

	const step: Step = legal?.outdated ? 'consent' : 'name';
	const namedBefore = step === 'name' && onboarding.step > NAME_STEP;
	if (namedBefore && !(await finished(event))) redirect(303, target(event));

	const version = (document: string) => legal?.documents.find((d) => d.document === document)?.current ?? null;
	return {
		layout: 'onboarding' as const,
		step,
		name,
		redirectTo: event.url.searchParams.get('redirect_to'),
		documents: { terms: version('terms'), privacy: version('privacy') },
		seo: { title: m.onb_page_title(), robots: 'noindex' as const },
	};
};

export const actions: Actions = {
	consent: async (event) => {
		const data = await event.request.formData();
		if (!data.get('agree')) return refuse(400, 'consent', { fields: { agree: 'required' } });
		const accepted = await acceptLegal(event, { marketing: data.get('marketing') === 'on' });
		if (!accepted.ok) return refuse(accepted.status, 'consent');
		const saved = await reachStep(event, NAME_STEP);
		if (!saved.ok && saved.code !== 'onboarding_completed') return refuse(saved.status, 'consent');
		redirect(303, withRedirect('/first-run', target(event)));
	},

	name: async (event) => {
		const name = String((await event.request.formData()).get('name') ?? '').trim();
		if (!name) return refuse(400, 'name', { fields: { name: 'required' }, values: { name } });
		const response = await apiFetch(event, '/api/profile', { method: 'PUT', body: JSON.stringify({ display_name: name }) }).catch(() => null);
		if (!response?.ok) return refuse(response?.status ?? 503, 'name', { values: { name } });
		const refused = await finished(event);
		if (refused) return refuse(refused.status, 'name', { values: { name } });
		redirect(303, target(event));
	},
};
