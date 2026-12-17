import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';

export const ROLES = ['business_owner', 'founder', 'ceo', 'builder', 'engineer', 'designer', 'marketer', 'freelancer', 'student', 'other'] as const;
export const BUSINESS_TYPES = ['food_beverage', 'retail', 'services', 'creative', 'technology', 'education', 'health_beauty', 'other'] as const;
export const TEAM_SIZES = ['1_5', '6_10', '11_50', '51_200', '201_plus'] as const;
export const HEARD_FROM = ['instagram', 'tiktok', 'youtube', 'google', 'ai_assistant', 'friend', 'community', 'x', 'facebook', 'other'] as const;
export const STEPS = ['consent', 'name', 'role', 'business', 'heard'] as const;

export type OnboardingStep = (typeof STEPS)[number];
export type Role = (typeof ROLES)[number];
export type BusinessType = (typeof BUSINESS_TYPES)[number];
export type TeamSize = (typeof TEAM_SIZES)[number];
export type HeardFrom = (typeof HEARD_FROM)[number];

export type OnboardingAnswers = {
	role: Role | null;
	businessType: BusinessType | null;
	teamSize: TeamSize | null;
	heardFrom: HeardFrom | null;
};

export type Onboarding = { needed: boolean; step: number; answers: OnboardingAnswers };

export type OnboardingChanges = {
	step?: number;
	role?: Role | '';
	business_type?: BusinessType | '';
	team_size?: TeamSize | '';
	heard_from?: HeardFrom | '';
};

export type SaveResult = { ok: true; onboarding: Onboarding } | { ok: false; status: number; code: string };

type Body = {
	needed?: unknown;
	step?: unknown;
	answers?: { role?: unknown; business_type?: unknown; team_size?: unknown; heard_from?: unknown };
};

const oneOf = <T extends string>(allowed: readonly T[], value: unknown): T | null => (allowed.includes(value as T) ? (value as T) : null);

function parse(body: Body): Onboarding {
	const answers = body.answers ?? {};
	const step = typeof body.step === 'number' && body.step >= 1 && body.step <= 5 ? body.step : 1;
	return {
		needed: body.needed === true,
		step,
		answers: {
			role: oneOf(ROLES, answers.role),
			businessType: oneOf(BUSINESS_TYPES, answers.business_type),
			teamSize: oneOf(TEAM_SIZES, answers.team_size),
			heardFrom: oneOf(HEARD_FROM, answers.heard_from),
		},
	};
}

export async function loadOnboarding(event: ApiEvent): Promise<Onboarding | null> {
	try {
		const response = await apiFetch(event, '/api/onboarding', undefined, { signedOut: 'return' });
		if (!response.ok) return null;
		return parse((await response.json()) as Body);
	} catch {
		return null;
	}
}

async function send(event: ApiEvent, path: string, method: 'PUT' | 'POST', body: object): Promise<SaveResult> {
	const response = await apiFetch(event, path, { method, body: JSON.stringify(body) }).catch(() => null);
	if (!response) return { ok: false, status: 503, code: 'unreachable' };
	if (!response.ok) return { ok: false, status: response.status, code: (await readApiError(response)).code ?? 'failed' };
	return { ok: true, onboarding: parse((await response.json()) as Body) };
}

export const saveOnboarding = (event: ApiEvent, changes: OnboardingChanges) => send(event, '/api/onboarding', 'PUT', changes);

export const completeOnboarding = (event: ApiEvent, skipped: boolean) => send(event, '/api/onboarding/complete', 'POST', { skipped });
