import { fail, redirect, type RequestEvent } from '@sveltejs/kit';
import type { PlanOffer, PlansForUser } from '$lib/adapters/api';
import { withRedirect, inviteCodeFrom } from '$lib/auth/redirects';
import { m } from '$lib/paraglide/messages';
import { apiFetch } from '$lib/server/api';
import { acceptLegal, loadLegalStatus } from '$lib/server/legal';
import {
	BUSINESS_TYPES,
	HEARD_FROM,
	ROLES,
	STEPS,
	TEAM_SIZES,
	completeOnboarding,
	loadOnboarding,
	saveOnboarding,
	type BusinessType,
	type OnboardingAnswers,
	type OnboardingChanges,
	type OnboardingStep,
	type Role,
	type TeamSize,
} from '$lib/server/onboarding';
import { startBillingCheckout, startCheckout } from '$lib/server/plan';
import { getAccess } from '$lib/server/platform';
import { safeRedirect } from '$lib/server/signIn';
import type { Actions, PageServerLoad } from './$types';

export type Step = OnboardingStep | 'finish';
export type FieldError = 'required';
export type StepFailure = { step: Step; fields: Record<string, FieldError>; values: Record<string, string>; failed: 'save' | 'checkout' | null };
export type CurrentPlan = {
	name: string;
	price: string;
	features: string[];
};

export type Offer = {
	id: string;
	name: string;
	price: string;
	priceIdr: number | null;
	promoLabel: string | null;
	promoPrice: string | null;
	promoPriceIdr: number | null;
	features: string[];
};

export type AnnualTerm = {
	months: number;
	discountPercent: number;
};

type BillingTermRow = {
	months: number;
	discount_percent: number;
	is_active: boolean;
};

type Org = { id: string; name: string };

const backendStep = (step: OnboardingStep) => STEPS.indexOf(step) + 1;
const target = (event: RequestEvent) => safeRedirect(event.url.searchParams.get('redirect_to'));
const isInvite = (event: RequestEvent) => inviteCodeFrom(target(event)) !== null;
const oneOf = <T extends string>(allowed: readonly T[], value: string): T | '' => (allowed.includes(value as T) ? (value as T) : '');

function stepHref(event: RequestEvent, step: Step): string {
	const params = new URLSearchParams({ step });
	const to = event.url.searchParams.get('redirect_to');
	if (to) params.set('redirect_to', to);
	return `/first-run?${params}`;
}

const refuse = (status: number, step: Step, fields: Record<string, FieldError>, values: Record<string, string> = {}, failed: StepFailure['failed'] = null) =>
	fail(status, { step, fields, values, failed } satisfies StepFailure);

async function readJson<T>(response: Response | null): Promise<T | null> {
	return response?.ok ? ((await response.json().catch(() => null)) as T | null) : null;
}

const get = async <T>(event: RequestEvent, path: string) => readJson<T>(await apiFetch(event, path).catch(() => null));

async function firstOrg(event: RequestEvent): Promise<Org | null> {
	const body = await get<Org[] | { orgs: Org[] }>(event, '/api/orgs');
	if (!body) return null;
	const orgs = Array.isArray(body) ? body : body.orgs;
	return orgs?.[0] ?? null;
}

function toOffer(plan: PlanOffer): Offer {
	return {
		id: plan.id,
		name: plan.name,
		price: plan.price_label,
		priceIdr: typeof plan.price_idr === 'number' ? plan.price_idr : null,
		promoLabel: plan.promo_label,
		promoPrice: plan.promo_price_label,
		promoPriceIdr: typeof plan.promo_price_idr === 'number' ? plan.promo_price_idr : null,
		features: plan.features.slice(0, 8),
	};
}

function pickAnnualTerm(terms: BillingTermRow[] | null): AnnualTerm | null {
	const found = terms?.find((term) => term.is_active && term.months === 12 && term.discount_percent > 0);
	return found ? { months: found.months, discountPercent: found.discount_percent } : null;
}

function pickCurrentPlan(plans: PlansForUser | null): CurrentPlan | null {
	if (!plans) return null;
	const current = plans.plans.find((plan) => plan.id === plans.current_plan_id) ?? plans.plans.find((plan) => plan.is_default);
	if (!current) return null;
	return {
		name: current.name,
		price: current.price_label,
		features: current.features.slice(0, 8),
	};
}

function pickUpgrades(plans: PlansForUser | null): Offer[] {
	if (!plans || plans.checkout_available !== true) return [];
	const current = plans.plans.find((plan) => plan.id === plans.current_plan_id);
	return plans.plans
		.filter(
			(plan) =>
				plan.is_active &&
				!plan.is_default &&
				plan.id !== plans.current_plan_id &&
				plan.sort_order > (current?.sort_order ?? 0) &&
				typeof (plan.promo_price_idr ?? plan.price_idr) === 'number',
		)
		.sort((a, b) => a.sort_order - b.sort_order)
		.map(toOffer);
}

function pickOffer(plans: PlansForUser | null): Offer | null {
	const upgrades = pickUpgrades(plans);
	if (!upgrades.length) return null;
	const starter = plans?.plans.find((plan) => plan.slug === 'starter');
	return (starter ? upgrades.find((item) => item.id === starter.id) : undefined) ?? upgrades[0];
}

const ROLE_LABEL: Record<Role, () => string> = {
	business_owner: m.onb_role_business_owner,
	founder: m.onb_role_founder,
	ceo: m.onb_role_ceo,
	builder: m.onb_role_builder,
	engineer: m.onb_role_engineer,
	designer: m.onb_role_designer,
	marketer: m.onb_role_marketer,
	freelancer: m.onb_role_freelancer,
	student: m.onb_role_student,
	other: m.onb_role_other,
};

const TYPE_LABEL: Record<BusinessType, () => string> = {
	food_beverage: m.onb_type_food_beverage,
	retail: m.onb_type_retail,
	services: m.onb_type_services,
	creative: m.onb_type_creative,
	technology: m.onb_type_technology,
	education: m.onb_type_education,
	health_beauty: m.onb_type_health_beauty,
	other: m.onb_type_other,
};

const SIZE_LABEL: Record<TeamSize, () => string> = {
	'1_5': m.onb_size_1_5,
	'6_10': m.onb_size_6_10,
	'11_50': m.onb_size_11_50,
	'51_200': m.onb_size_51_200,
	'201_plus': m.onb_size_201_plus,
};

function memoryLines(answers: OnboardingAnswers, workspace: string): string {
	return [
		answers.role && m.onb_memory_role({ value: ROLE_LABEL[answers.role]() }),
		workspace && m.onb_memory_workspace({ value: workspace }),
		answers.businessType && m.onb_memory_type({ value: TYPE_LABEL[answers.businessType]() }),
		answers.teamSize && m.onb_memory_size({ value: SIZE_LABEL[answers.teamSize]() }),
	]
		.filter(Boolean)
		.join('\n');
}

export const load: PageServerLoad = async (event) => {
	if (!event.locals.accessToken) redirect(303, withRedirect('/sign-in', `${event.url.pathname}${event.url.search}`));
	const [access, onboarding, legal, profile, org] = await Promise.all([
		getAccess(event),
		loadOnboarding(event),
		loadLegalStatus(event),
		get<{ display_name?: string | null }>(event, '/api/profile'),
		firstOrg(event),
	]);
	if (access?.blocked) redirect(303, '/beta-closed');
	if (!onboarding?.needed) redirect(303, target(event));

	const consentOwed = legal?.outdated ?? false;
	const steps = STEPS.filter((step) => step !== 'consent' || consentOwed);
	const saved = STEPS[onboarding.step - 1];
	const reached = Math.max(steps.indexOf(saved), 0);
	const asked = event.url.searchParams.get('step');
	const askedIndex = steps.indexOf(asked as OnboardingStep);

	let step: Step = steps[reached];
	if (consentOwed) step = 'consent';
	else if (asked === 'finish' && saved === 'heard') step = 'finish';
	else if (askedIndex >= 0 && askedIndex <= reached) step = steps[askedIndex];

	const finishing = step === 'finish';
	const [plans, usage, terms] = finishing
		? await Promise.all([
				get<PlansForUser>(event, '/api/plans'),
				get<{ plan?: { name?: string }; builds?: { left?: number | null } }>(event, '/api/me/plan'),
				get<BillingTermRow[]>(event, '/api/billing/terms'),
			])
		: [null, null, null];
	const left = usage?.builds?.left;
	const index = finishing ? steps.length : steps.indexOf(step as OnboardingStep);
	const invite = isInvite(event);
	return {
		layout: 'onboarding' as const,
		step,
		index,
		total: steps.length,
		back: index > 0 && !finishing && steps[index - 1] !== 'consent' ? stepHref(event, steps[index - 1]) : null,
		answers: onboarding.answers,
		name: profile?.display_name ?? '',
		workspace: org?.name ?? '',
		invite,
		redirectTo: event.url.searchParams.get('redirect_to'),
		documents: { terms: legal?.documents.find((d) => d.document === 'terms')?.current ?? null, privacy: legal?.documents.find((d) => d.document === 'privacy')?.current ?? null },
		currentPlan: finishing && !invite ? pickCurrentPlan(plans) : null,
		offer: finishing && !invite ? pickOffer(plans) : null,
		upgrades: finishing && !invite ? pickUpgrades(plans) : [],
		annualTerm: finishing && !invite ? pickAnnualTerm(terms) : null,
		planLine: usage?.plan?.name && typeof left === 'number' ? m.onb_finish_plan({ plan: usage.plan.name, left: String(left) }) : null,
		seo: { title: m.onb_page_title(), robots: 'noindex' as const },
	};
};

const field = (data: FormData, key: string) => String(data.get(key) ?? '').trim();
const skipping = (data: FormData) => data.get('skip') === '1';

async function save(event: RequestEvent, step: Step, changes: OnboardingChanges, values: Record<string, string> = {}) {
	const saved = await saveOnboarding(event, changes);
	if (saved.ok) return { answers: saved.onboarding.answers };
	if (saved.code === 'onboarding_completed') redirect(303, target(event));
	return { refused: refuse(saved.status, step, {}, values, 'save') };
}

async function finish(event: RequestEvent, values: Record<string, string> = {}) {
	const done = await completeOnboarding(event, false);
	if (!done.ok && done.code !== 'onboarding_completed') return refuse(done.status, 'finish', {}, values, 'save');
	return null;
}

export const actions: Actions = {
	consent: async (event) => {
		const data = await event.request.formData();
		if (!data.get('agree')) return refuse(400, 'consent', { agree: 'required' });
		const accepted = await acceptLegal(event, { marketing: data.get('marketing') === 'on' });
		if (!accepted.ok) return refuse(accepted.status, 'consent', {}, {}, 'save');
		const saved = await save(event, 'consent', { step: backendStep('name') });
		if (saved.refused) return saved.refused;
		redirect(303, stepHref(event, 'name'));
	},

	name: async (event) => {
		const name = field(await event.request.formData(), 'name');
		if (!name) return refuse(400, 'name', { name: 'required' }, { name });
		const response = await apiFetch(event, '/api/profile', { method: 'PUT', body: JSON.stringify({ display_name: name }) }).catch(() => null);
		if (!response?.ok) return refuse(response?.status ?? 503, 'name', {}, { name }, 'save');
		const saved = await save(event, 'name', { step: backendStep('role') }, { name });
		if (saved.refused) return saved.refused;
		redirect(303, stepHref(event, 'role'));
	},

	role: async (event) => {
		const data = await event.request.formData();
		const role = skipping(data) ? '' : oneOf(ROLES, field(data, 'role'));
		const saved = await save(event, 'role', role ? { role, step: backendStep('business') } : { step: backendStep('business') }, { role });
		if (saved.refused) return saved.refused;
		redirect(303, stepHref(event, 'business'));
	},

	business: async (event) => {
		const data = await event.request.formData();
		if (skipping(data)) {
			const saved = await save(event, 'business', { step: backendStep('heard') });
			if (saved.refused) return saved.refused;
			redirect(303, stepHref(event, 'heard'));
		}
		const values = { workspace: field(data, 'workspace'), type: oneOf(BUSINESS_TYPES, field(data, 'type')), size: oneOf(TEAM_SIZES, field(data, 'size')) };
		const invite = isInvite(event);
		if (!invite && !values.workspace) return refuse(400, 'business', { workspace: 'required' }, values);

		const changes: OnboardingChanges = { step: backendStep('heard') };
		if (values.type) changes.business_type = values.type;
		if (values.size) changes.team_size = values.size;
		const saved = await save(event, 'business', changes, values);
		if (saved.refused) return saved.refused;

		if (!invite) {
			const org = await firstOrg(event);
			if (org && org.name !== values.workspace) {
				const renamed = await apiFetch(event, `/api/orgs/${org.id}`, { method: 'PATCH', body: JSON.stringify({ name: values.workspace }) }).catch(() => null);
				if (!renamed?.ok) return refuse(renamed?.status ?? 503, 'business', {}, values, 'save');
			}
		}
		const lines = memoryLines(saved.answers, invite ? '' : values.workspace);
		if (lines) {
			const memory = await get<{ text?: string }>(event, '/api/memory/profile');
			if (memory && !memory.text?.trim()) await apiFetch(event, '/api/memory/profile', { method: 'PUT', body: JSON.stringify({ text: lines }) }).catch(() => null);
		}
		redirect(303, stepHref(event, 'heard'));
	},

	heard: async (event) => {
		const data = await event.request.formData();
		const heard = skipping(data) ? '' : oneOf(HEARD_FROM, field(data, 'heard'));
		const saved = await save(event, 'heard', heard ? { heard_from: heard, step: backendStep('heard') } : { step: backendStep('heard') });
		if (saved.refused) return saved.refused;
		redirect(303, stepHref(event, 'finish'));
	},

	start: async (event) => {
		const refused = await finish(event);
		if (refused) return refused;
		redirect(303, target(event));
	},

	upgrade: async (event) => {
		const data = await event.request.formData();
		const plan = field(data, 'plan');
		const monthsRaw = Number(field(data, 'months'));
		const months = Number.isInteger(monthsRaw) && monthsRaw > 1 ? monthsRaw : 1;
		const started = plan ? (months > 1 ? await startBillingCheckout(event, plan, months) : await startCheckout(event, plan)) : null;
		if (!started || !('url' in started)) return refuse(started?.status ?? 400, 'finish', {}, { plan }, 'checkout');
		const refused = await finish(event, { plan });
		if (refused) return refused;
		redirect(303, started.url);
	},
};
