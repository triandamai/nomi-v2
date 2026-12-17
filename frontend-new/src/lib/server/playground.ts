import { isRedirect } from '@sveltejs/kit';
import type { ProjectList } from '$lib/adapters/api';
import { apiFetch, apiUrl, type ApiEvent } from './api';
import { readApiError } from './apiError';
import { setSession } from './session';

export type DemoStatus = { open: boolean; full: boolean; usedTokens: number; budgetTokens: number; model: string | null; keepDays: number };

export type DemoUsage = { used: number; allowance: number };

export type Visitor = { kind: 'none' } | { kind: 'member' } | { kind: 'visitor'; projectId: string | null };

export type VisitProblem = 'off' | 'full' | 'rate_limited' | 'failed';

const CLOSED: DemoStatus = { open: false, full: false, usedTokens: 0, budgetTokens: 0, model: null, keepDays: 0 };

export async function demoStatus(fetchFn: typeof fetch): Promise<DemoStatus | null> {
	try {
		const response = await fetchFn(apiUrl('/api/playground/status'));
		if (!response.ok) return response.status === 404 ? CLOSED : null;
		const body = (await response.json()) as { open: boolean; full: boolean; used_tokens: number; budget_tokens: number; model: string | null; keep_days: number };
		return { open: body.open, full: body.full, usedTokens: body.used_tokens, budgetTokens: body.budget_tokens, model: body.model, keepDays: body.keep_days };
	} catch {
		return null;
	}
}

async function quietly(event: ApiEvent, path: string, init?: RequestInit): Promise<Response | null> {
	try {
		return await apiFetch(event, path, init, { signedOut: 'return' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return null;
	}
}

export async function whoIsHere(event: ApiEvent): Promise<Visitor> {
	if (!event.locals.accessToken) return { kind: 'none' };
	const access = await quietly(event, '/api/platform/access');
	if (!access?.ok) return { kind: 'none' };
	const { playground } = (await access.json()) as { playground?: boolean };
	if (!playground) return { kind: 'member' };
	const list = await quietly(event, '/api/projects');
	const projects = list?.ok ? ((await list.json()) as ProjectList).projects : [];
	return { kind: 'visitor', projectId: projects[0]?.id ?? null };
}

export async function demoUsage(event: ApiEvent): Promise<DemoUsage | null> {
	const response = await quietly(event, '/api/usage/brief');
	if (!response?.ok) return null;
	const brief = (await response.json()) as { plan: { monthly_tokens: number }; tokens_used: number };
	return { used: brief.tokens_used, allowance: brief.plan.monthly_tokens };
}

export async function startVisit(event: ApiEvent, address: string, locale: string): Promise<{ ok: true } | { ok: false; problem: VisitProblem }> {
	const response = await event
		.fetch(apiUrl('/api/playground/session'), {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', 'X-Forwarded-For': address },
			body: JSON.stringify({ locale }),
		})
		.catch(() => null);
	if (!response) return { ok: false, problem: 'failed' };
	if (response.ok) {
		const tokens = (await response.json()) as { access_token: string; refresh_token: string };
		setSession(event.cookies, tokens);
		event.locals.accessToken = tokens.access_token;
		return { ok: true };
	}
	const { code } = await readApiError(response);
	if (code === 'playground_off') return { ok: false, problem: 'off' };
	if (code === 'playground_full') return { ok: false, problem: 'full' };
	if (code === 'rate_limited') return { ok: false, problem: 'rate_limited' };
	return { ok: false, problem: 'failed' };
}
