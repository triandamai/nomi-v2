import { json } from '@sveltejs/kit';
import type { OrgSummary } from '$lib/adapters/api';
import { businessTypeLabel, roleLabel, type PlanLeft } from '$lib/onboarding/about';
import { knownAnswers, type OnboardingAnswers } from '$lib/onboarding/answers';
import { m } from '$lib/paraglide/messages';
import { apiFetch, type ApiEvent } from '$lib/server/api';
import { loadProfile, saveProfile } from '$lib/server/memory';
import { answerLater } from '$lib/server/onboarding';
import type { RequestHandler } from './$types';

async function read<T>(event: ApiEvent, path: string): Promise<T | null> {
	const response = await apiFetch(event, path).catch(() => null);
	return response?.ok ? ((await response.json().catch(() => null)) as T | null) : null;
}

async function tellTheCrew(event: ApiEvent, { role, businessType }: OnboardingAnswers): Promise<void> {
	const lines = [role && m.onb_memory_role({ value: roleLabel[role]() }), businessType && m.onb_memory_type({ value: businessTypeLabel[businessType]() })].filter(Boolean);
	if (lines.length === 0) return;
	const memory = await loadProfile(event);
	if (memory && !memory.text?.trim()) await saveProfile(event, lines.join('\n'));
}

async function theirPlan(event: ApiEvent): Promise<PlanLeft | null> {
	const [answered, usage] = await Promise.all([
		read<OrgSummary[] | { orgs: OrgSummary[] }>(event, '/api/orgs'),
		read<{ plan?: { name?: string }; builds?: { left?: number | null } }>(event, '/api/me/plan'),
	]);
	const orgs = Array.isArray(answered) ? answered : (answered?.orgs ?? []);
	const name = usage?.plan?.name;
	return name && orgs.some((org) => org.role === 'owner') ? { name, left: usage.builds?.left ?? null } : null;
}

export const POST: RequestHandler = async (event) => {
	const answers = knownAnswers((await event.request.json().catch(() => null)) ?? {});
	const saved = await answerLater(event, answers);
	if (!saved.ok) return json({ error: saved.code }, { status: saved.status });
	const [plan] = await Promise.all([theirPlan(event), tellTheCrew(event, answers).catch(() => null)]);
	return json({ plan });
};
