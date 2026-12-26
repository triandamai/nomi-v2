import type { PlanOffer, PlanTerm } from '$lib/adapters/api';
import { formatTokens } from '$lib/adapters/shell';
import { m } from '$lib/paraglide/messages';

const MB_PER_GB = 1024;

export type PlanLine = { kind: 'tokens' | 'pictures' | 'projects' | 'storage' | 'people' | 'crew' | 'domain' | 'extra'; text: string; key?: string };

const storage = (mb: number) => (mb >= MB_PER_GB ? `${Math.floor((mb / MB_PER_GB) * 10) / 10} GB` : `${mb} MB`);

export function planIncludes(plan: PlanOffer): PlanLine[] {
	const { monthly_pictures: pictures = 0, max_projects: projects, max_storage_mb: room, max_org_members: people, max_custom_crew: crew } = plan;
	const lines: (PlanLine | null)[] = [
		{ kind: 'tokens', text: m.plan_tokens_month({ allowance: formatTokens(plan.monthly_tokens) }) },
		pictures > 0 ? { kind: 'pictures', text: pictures === 1 ? m.plan_has_picture() : m.plan_has_pictures({ count: pictures }) } : null,
		{ kind: 'projects', text: projects == null ? m.plan_has_projects_any() : projects === 1 ? m.plan_has_project() : m.plan_has_projects({ count: projects }) },
		room == null ? null : { kind: 'storage', text: m.plan_has_storage({ size: storage(room) }) },
		people == null ? { kind: 'people', text: m.plan_has_people_any() } : people > 1 ? { kind: 'people', text: m.plan_has_people({ count: people }) } : null,
		crew == null ? { kind: 'crew', text: m.plan_has_crew_any() } : crew > 0 ? { kind: 'crew', text: m.plan_has_crew({ count: crew }) } : null,
		plan.custom_domain ? { kind: 'domain', text: m.plan_has_domain() } : null,
		...plan.features.map((text, index) => ({ kind: 'extra' as const, text, key: `${index}:${text}` })),
	];
	return lines.filter((line) => line !== null);
}

type PlanPrice = { month: number; before: number | null; total: number };

export function planPrice(plan: PlanOffer, term: Pick<PlanTerm, 'months' | 'discount_percent'>): PlanPrice | null {
	if (plan.price_idr == null) return null;
	const full = (plan.promo_price_idr ?? plan.price_idr) * term.months;
	const total = full - Math.floor((full * term.discount_percent) / 100);
	const month = Math.round(total / term.months);
	return { month, before: month < plan.price_idr ? plan.price_idr : null, total };
}
