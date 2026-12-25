import { m } from '$lib/paraglide/messages';
import type { BusinessType, HeardFrom, OnboardingAnswers, Role } from './answers';

export type AboutKey = keyof OnboardingAnswers;
export type PlanLeft = { name: string; left: number | null };
export type AboutSaved = { plan: PlanLeft | null } | null;
export type AboutQuestion = { key: AboutKey; title: string; options: { value: string; title: string }[] };

export const roleLabel: Record<Role, () => string> = {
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

export const businessTypeLabel: Record<BusinessType, () => string> = {
	food_beverage: m.onb_type_food_beverage,
	retail: m.onb_type_retail,
	services: m.onb_type_services,
	creative: m.onb_type_creative,
	technology: m.onb_type_technology,
	education: m.onb_type_education,
	health_beauty: m.onb_type_health_beauty,
	other: m.onb_type_other,
};

const heardFromLabel: Record<HeardFrom, () => string> = {
	instagram: m.onb_heard_instagram,
	tiktok: m.onb_heard_tiktok,
	youtube: m.onb_heard_youtube,
	google: m.onb_heard_google,
	ai_assistant: m.onb_heard_ai_assistant,
	friend: m.onb_heard_friend,
	community: m.onb_heard_community,
	x: m.onb_heard_x,
	facebook: m.onb_heard_facebook,
	other: m.onb_heard_other,
};

const EVERYDAY_ROLES: Role[] = ['business_owner', 'freelancer', 'marketer', 'designer', 'engineer', 'student', 'founder', 'other'];
const choices = <T extends string>(values: T[], label: Record<T, () => string>) => values.map((value) => ({ value, title: label[value]() }));
const all = <T extends string>(label: Record<T, () => string>) => choices(Object.keys(label) as T[], label);

export function aboutQuestions(known: OnboardingAnswers): AboutQuestion[] {
	const questions: AboutQuestion[] = [
		{ key: 'role', title: m.about_role(), options: choices(EVERYDAY_ROLES, roleLabel) },
		{ key: 'businessType', title: m.about_type(), options: all(businessTypeLabel) },
		{ key: 'heardFrom', title: m.about_heard(), options: all(heardFromLabel) },
	];
	return questions.filter((question) => known[question.key] === null);
}

export async function saveAbout(answers: Partial<Record<AboutKey, string>>): Promise<AboutSaved> {
	const response = await fetch('/about-you', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(answers) }).catch(() => null);
	return response?.ok ? ((await response.json()) as { plan: PlanLeft | null }) : null;
}
