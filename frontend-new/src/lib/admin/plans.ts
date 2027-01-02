import { m } from '$lib/paraglide/messages';
import type { Plan, PlanModels } from './api';
import { endOfDayUtc } from './format';

// A plan as the admin form writes it, checked as the backend checks it (nomi_usage::plans::
// PlanInput::validate), so a mistake is said on the page before anything is sent.

/** The tones a plan's card can wear, in the backend's order (CARD_TONES). */
export const CARD_TONES = ['glow', 'ember', 'sky', 'tide', 'bloom', 'citrus', 'dusk', 'slate'] as const;
export const SANDBOX_SIZES = ['small', 'default', 'large'] as const;

/** The models that make pictures, in the backend's order (nomi_tools_images::OFFERED_MODELS). */
export const PICTURE_MODELS = [
	{ value: 'meta/muse-image-2', label: 'Muse Image 2' },
	{ value: 'google/gemini-nano-banana-2.1', label: 'Nano Banana 2.1' },
] as const;
/** The kinds of work a plan can have a model of its own for. */
export const PLAN_JOBS = ['chat', 'files', 'coding', 'design', 'design_pictures', 'make_pictures'] as const satisfies readonly (keyof PlanModels)[];
export type PlanJob = (typeof PLAN_JOBS)[number];

export type PlanInput = {
	slug: string;
	name: string;
	description: string;
	monthly_tokens: number;
	price_label: string;
	price_idr: number | null;
	features: string[];
	card_tone: string;
	promo_label: string | null;
	promo_price_label: string | null;
	promo_price_idr: number | null;
	promo_ends_at: string | null;
	is_active: boolean;
	sort_order: number;
	monthly_pictures?: number;
	max_projects?: number | null;
	max_orgs?: number | null;
	max_org_members?: number | null;
	max_custom_crew?: number | null;
	max_storage_mb?: number | null;
	custom_domain?: boolean;
	sandbox_size?: string | null;
	all_models?: boolean;
	model_ids?: string[];
	/** Left out: as they are. */
	models?: PlanModels;
};

const text = (form: FormData, name: string): string => {
	const value = form.get(name);
	return typeof value === 'string' ? value.trim() : '';
};

const digits = (form: FormData, name: string): string => text(form, name).replace(/[\s,._]/g, '');

/** Build a PUT payload from an existing plan so toggling one field keeps prices and limits intact. */
export function planToInput(plan: Plan, over: Partial<PlanInput> = {}): PlanInput {
	return {
		slug: plan.slug,
		name: plan.name,
		description: plan.description,
		monthly_tokens: plan.monthly_tokens,
		price_label: plan.price_label,
		price_idr: plan.price_idr ?? null,
		features: plan.features,
		card_tone: plan.card_tone,
		promo_label: plan.promo_label,
		promo_price_label: plan.promo_price_label,
		promo_price_idr: plan.promo_price_idr ?? null,
		promo_ends_at: plan.promo_ends_at,
		is_active: plan.is_active,
		sort_order: plan.sort_order,
		...(plan.monthly_pictures !== undefined ? { monthly_pictures: plan.monthly_pictures } : {}),
		...(plan.max_projects !== undefined ? { max_projects: plan.max_projects } : {}),
		...(plan.max_orgs !== undefined ? { max_orgs: plan.max_orgs } : {}),
		...(plan.max_org_members !== undefined ? { max_org_members: plan.max_org_members } : {}),
		...(plan.max_custom_crew !== undefined ? { max_custom_crew: plan.max_custom_crew } : {}),
		...(plan.max_storage_mb !== undefined ? { max_storage_mb: plan.max_storage_mb } : {}),
		...(plan.custom_domain !== undefined ? { custom_domain: plan.custom_domain } : {}),
		...(plan.sandbox_size !== undefined ? { sandbox_size: plan.sandbox_size } : {}),
		...(plan.all_models !== undefined ? { all_models: plan.all_models } : {}),
		...(plan.model_ids !== undefined ? { model_ids: plan.model_ids } : {}),
		...(plan.models !== undefined ? { models: plan.models } : {}),
		...over,
	};
}

/** The plan from the form, or what's wrong with it. */
export function planFromForm(form: FormData): { ok: true; input: PlanInput } | { ok: false; message: string } {
	const name = text(form, 'name');
	const slug = text(form, 'slug').toLowerCase();
	const tokens = digits(form, 'monthly_tokens');
	const pictures = text(form, 'monthly_pictures');
	const priceIdrRaw = digits(form, 'price_idr');
	const promoPriceIdrRaw = digits(form, 'promo_price_idr');
	const tone = text(form, 'card_tone');
	const ends = text(form, 'promo_ends_at');
	const order = text(form, 'sort_order');
	const sandboxSize = text(form, 'sandbox_size').toLowerCase();
	const parseLimit = (field: string): { ok: true; value: number | null } | { ok: false } => {
		const raw = digits(form, field);
		if (!raw) return { ok: true, value: null };
		if (!/^\d+$/.test(raw)) return { ok: false };
		return { ok: true, value: Number(raw) };
	};
	const maxProjects = parseLimit('max_projects');
	const maxOrgs = parseLimit('max_orgs');
	const maxOrgMembers = parseLimit('max_org_members');
	const maxCustomCrew = parseLimit('max_custom_crew');
	const maxStorageMb = parseLimit('max_storage_mb');
	if (!name) return { ok: false, message: m.admin_plan_name_required() };
	if (!/^[a-z0-9-]+$/.test(slug)) return { ok: false, message: m.admin_plan_slug_invalid() };
	if (!/^\d+$/.test(tokens) || Number(tokens) <= 0) return { ok: false, message: m.admin_plan_tokens_invalid() };
	if (!/^(\d+|\d{1,3}([.,]\d{3})+)$/.test(pictures)) return { ok: false, message: m.admin_plan_pictures_invalid() };
	if (priceIdrRaw && (!/^\d+$/.test(priceIdrRaw) || Number(priceIdrRaw) <= 0)) return { ok: false, message: m.admin_plan_price_idr_invalid() };
	if (promoPriceIdrRaw && !/^\d+$/.test(promoPriceIdrRaw)) return { ok: false, message: m.admin_plan_promo_price_idr_invalid() };
	if (!(CARD_TONES as readonly string[]).includes(tone)) return { ok: false, message: m.admin_plan_tone_invalid() };
	const promoEndsAt = ends ? endOfDayUtc(ends) : null;
	if (ends && !promoEndsAt) return { ok: false, message: m.admin_plan_promo_ends_invalid() };
	if (order && !/^-?\d+$/.test(order)) return { ok: false, message: m.admin_plan_order_invalid() };
	if (!maxProjects.ok || !maxOrgs.ok || !maxOrgMembers.ok || !maxCustomCrew.ok || !maxStorageMb.ok) return { ok: false, message: m.admin_plan_limit_invalid() };
	if (sandboxSize && !(SANDBOX_SIZES as readonly string[]).includes(sandboxSize)) return { ok: false, message: m.admin_plan_sandbox_size_invalid() };
	const customDomain = form.has('custom_domain') ? form.get('custom_domain') === 'on' : true;
	const allModels = form.has('all_models') ? form.get('all_models') === 'on' : true;
	const modelIds = allModels
		? []
		: Array.from(
				new Set(
					form
						.getAll('model_ids')
						.filter((value): value is string => typeof value === 'string')
						.map((value) => value.trim())
						.filter(Boolean),
				),
			);
	const jobs = PLAN_JOBS.every((job) => form.has(`job_${job}`)) ? (Object.fromEntries(PLAN_JOBS.map((job) => [job, text(form, `job_${job}`) || null])) as PlanModels) : null;
	return {
		ok: true,
		input: {
			slug,
			name,
			description: text(form, 'description'),
			monthly_tokens: Number(tokens),
			price_label: text(form, 'price_label'),
			price_idr: priceIdrRaw ? Number(priceIdrRaw) : null,
			features: text(form, 'features')
				.split('\n')
				.map((line) => line.trim())
				.filter(Boolean),
			card_tone: tone,
			promo_label: text(form, 'promo_label') || null,
			promo_price_label: text(form, 'promo_price_label') || null,
			promo_price_idr: promoPriceIdrRaw ? Number(promoPriceIdrRaw) : null,
			promo_ends_at: promoEndsAt,
			is_active: form.get('is_active') === 'on',
			sort_order: order ? Number(order) : 0,
			monthly_pictures: Number(pictures.replace(/[.,]/g, '')),
			max_projects: maxProjects.value,
			max_orgs: maxOrgs.value,
			max_org_members: maxOrgMembers.value,
			max_custom_crew: maxCustomCrew.value,
			max_storage_mb: maxStorageMb.value,
			custom_domain: customDomain,
			sandbox_size: sandboxSize || null,
			all_models: allModels,
			model_ids: modelIds,
			...(jobs && { models: jobs }),
		},
	};
}
