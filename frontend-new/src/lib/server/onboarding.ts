import { knownAnswers, type OnboardingAnswers } from '$lib/onboarding/answers';
import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';

export const NAME_STEP = 2;

export type Onboarding = { needed: boolean; step: number; askLater: boolean; answers: OnboardingAnswers };

export type SaveResult = { ok: true; onboarding: Onboarding } | { ok: false; status: number; code: string };

type Body = {
	needed?: unknown;
	step?: unknown;
	ask_later?: unknown;
	answers?: { role?: unknown; business_type?: unknown; heard_from?: unknown };
};

function parse(body: Body): Onboarding {
	const { role, business_type, heard_from } = body.answers ?? {};
	return {
		needed: body.needed === true,
		step: typeof body.step === 'number' && body.step >= 1 && body.step <= 5 ? body.step : 1,
		askLater: body.ask_later === true,
		answers: knownAnswers({ role, businessType: business_type, heardFrom: heard_from }),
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

export const reachStep = (event: ApiEvent, step: number) => send(event, '/api/onboarding', 'PUT', { step });

export const completeOnboarding = (event: ApiEvent) => send(event, '/api/onboarding/complete', 'POST', { skipped: false });

export const answerLater = (event: ApiEvent, { role, businessType, heardFrom }: OnboardingAnswers) =>
	send(event, '/api/onboarding/later', 'POST', { ...(role && { role }), ...(businessType && { business_type: businessType }), ...(heardFrom && { heard_from: heardFrom }) });
