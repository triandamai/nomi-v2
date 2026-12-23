import { isRedirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { PaymentResult, PlanPayment, PlanQuote, PlansForUser, PlanSubscription, PlanTerm, UsageMonth } from '$lib/adapters/api';
import { apiFetch, type ApiEvent } from './api';

// Settings › Plan & usage's calls to the backend, as the person: a month of their usage (this
// one unless asked), the plans and which one they're on, what they paid, and buying a plan. Logic and API use from the old app (frontend/src/routes/(app)/billing).

export type PlanData = { usage: UsageMonth; plans: PlansForUser | null; terms: PlanTerm[]; subscription: PlanSubscription | null; payments: PlanPayment[] };

async function read<T>(event: ApiEvent, path: string): Promise<T | null> {
	try {
		const response = await apiFetch(event, path);
		return response.ok ? ((await response.json()) as T) : null;
	} catch (error) {
		if (isRedirect(error)) throw error;
		return null;
	}
}

export async function loadPlan(event: ApiEvent, month: string | null): Promise<PlanData | null> {
	const query = month && /^\d{4}-\d{2}$/.test(month) ? `?month=${month}` : '';
	const [usage, plans, terms, subscription, payments] = await Promise.all([
		read<UsageMonth>(event, `/api/usage${query}`),
		read<PlansForUser>(event, '/api/plans'),
		read<PlanTerm[]>(event, '/api/billing/terms'),
		read<PlanSubscription>(event, '/api/billing/subscription'),
		read<PlanPayment[]>(event, '/api/billing/payments'),
	]);
	if (!usage) return null;
	return { usage, plans, terms: Array.isArray(terms) ? terms : [], subscription, payments: Array.isArray(payments) ? payments : [] };
}

export type Purchase = { planId: string; months: number; code: string };
type Refused = { ok: false; status: number; field?: 'code'; message: string };

const CODE_REFUSALS: [RegExp, () => string][] = [
	[/don't recognise that code/, m.plan_code_unknown],
	[/isn't valid yet/, m.plan_code_early],
	[/expired|isn't active|been used up/, m.plan_code_ended],
	[/already used that coupon/, m.plan_code_used],
	[/isn't valid for this plan/, m.plan_code_wrong_plan],
	[/needs at least/, m.plan_code_longer],
	[/first payment/, m.plan_code_first],
	[/your own referral code/, m.plan_code_own],
];

function refusal(status: number, said: string): Refused {
	const code = CODE_REFUSALS.find(([pattern]) => pattern.test(said));
	if (code) return { ok: false, status, field: 'code', message: code[1]() };
	return { ok: false, status, message: status === 503 ? m.plan_checkout_unconfigured() : m.plan_checkout_failed() };
}

async function sendBilling<T>(event: ApiEvent, path: string, method: string, body?: unknown): Promise<{ ok: true; data: T } | Refused> {
	try {
		const response = await apiFetch(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
		if (!response.ok) return refusal(response.status, await response.text());
		return { ok: true, data: (await response.json()) as T };
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 502, message: m.plan_checkout_failed() };
	}
}

const purchaseBody = ({ planId, months, code }: Purchase) => ({ plan_id: planId, months, ...(code && { code }) });

export const quotePlan = (event: ApiEvent, purchase: Purchase) => sendBilling<PlanQuote>(event, '/api/billing/quote', 'POST', purchaseBody(purchase));

export async function buyPlan(event: ApiEvent, purchase: Purchase): Promise<{ ok: true; url: string } | Refused> {
	const started = await sendBilling<{ payment_id: string; status: string; invoice_url: string | null }>(event, '/api/billing/checkout', 'POST', purchaseBody(purchase));
	if (!started.ok) return started;
	const { payment_id, status, invoice_url } = started.data;
	if (status === 'paid') return { ok: true, url: `/settings/plan?payment=${encodeURIComponent(payment_id)}` };
	if (invoice_url && URL.canParse(invoice_url) && new URL(invoice_url).protocol === 'https:') return { ok: true, url: invoice_url };
	return refusal(502, '');
}

export const setAutoRenew = (event: ApiEvent, on: boolean) => sendBilling<{ auto_renew: boolean }>(event, '/api/billing/auto-renew', 'PUT', { auto_renew: on });

export const cancelPayment = (event: ApiEvent, id: string) => sendBilling<PlanPayment>(event, `/api/billing/payments/${encodeURIComponent(id)}/cancel`, 'POST');

async function post(event: ApiEvent, path: string): Promise<Response | null> {
	try {
		return await apiFetch(event, path, { method: 'POST' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return null;
	}
}

/** Asks to be told when a plan without a price opens; false when that couldn't be saved. */
export async function joinWaitlist(event: ApiEvent, planId: string): Promise<boolean> {
	return Boolean((await post(event, `/api/plans/${encodeURIComponent(planId)}/waitlist`))?.ok);
}

/**
 * The payment gateway's page to pay a month of a plan on, or the backend's reason it can't start
 * (`already_on_plan`, `not_for_sale`, `payments_not_configured`, `gateway_error`). The page is only
 * ever an https address: the person is sent straight to it.
 */
export async function startCheckout(event: ApiEvent, planId: string): Promise<{ url: string } | { error: string; status: number }> {
	const response = await post(event, `/api/plans/${encodeURIComponent(planId)}/checkout`);
	if (!response) return { error: 'gateway_error', status: 503 };
	const body = (await response.json().catch(() => ({}))) as { url?: string; error?: string };
	if (!response.ok) return { error: body.error ?? 'gateway_error', status: response.status };
	try {
		if (body.url && new URL(body.url).protocol === 'https:') return { url: body.url };
	} catch {
		// Not an address: refused below.
	}
	return { error: 'gateway_error', status: 502 };
}

export async function startBillingCheckout(event: ApiEvent, planId: string, months: number): Promise<{ url: string } | { error: string; status: number }> {
	let response: Response | null = null;
	try {
		response = await apiFetch(event, '/api/billing/checkout', { method: 'POST', body: JSON.stringify({ plan_id: planId, months }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { error: 'gateway_error', status: 503 };
	}
	const body = (await response.json().catch(() => ({}))) as { invoice_url?: string | null; error?: string };
	if (!response.ok) return { error: body.error ?? 'gateway_error', status: response.status };
	try {
		if (body.invoice_url && new URL(body.invoice_url).protocol === 'https:') return { url: body.invoice_url };
	} catch {
		// Not an address: refused below.
	}
	return { error: 'gateway_error', status: 502 };
}

/** A payment of the person's (the gateway sends them back with its id); null for any other. */
export async function loadPayment(event: ApiEvent, id: string): Promise<PaymentResult | null> {
	if (!/^[0-9a-zA-Z-]+$/.test(id)) return null;
	return read<PaymentResult>(event, `/api/billing/payments/${id}`);
}
