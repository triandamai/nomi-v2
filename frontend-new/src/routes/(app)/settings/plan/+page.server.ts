import { error, fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { buyPlan, cancelPayment, joinWaitlist, loadPayment, loadPlan, quotePlan, setAutoRenew, type Purchase } from '$lib/server/plan';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:plan');
	const paymentId = event.url.searchParams.get('payment');
	const payment = paymentId ? await loadPayment(event, paymentId) : null;
	const data = await loadPlan(event, event.url.searchParams.get('month'));
	if (!data) error(503, { message: m.usage_load_failed() });
	return { title: m.settings_plan(), v4: true, csv: `/settings/plan/usage.csv?month=${data.usage.month}`, payment, ...data };
};

const field = (form: FormData, name: string) => String(form.get(name) ?? '').trim();
const refused = ({ status, field, message }: { status: number; field?: string; message: string }) => fail(status, { field, message });

function purchaseOf(form: FormData): Purchase | null {
	const [planId, months, code] = [field(form, 'plan'), Number(field(form, 'months') || 1), field(form, 'code')];
	return planId && Number.isInteger(months) && months > 0 ? { planId, months, code } : null;
}

export const actions: Actions = {
	waitlist: async (event) => {
		const plan = field(await event.request.formData(), 'plan');
		if (!plan) return fail(400, { message: m.plan_pick() });
		return (await joinWaitlist(event, plan)) ? { waitlisted: plan } : fail(502, { message: m.plan_waitlist_failed() });
	},
	quote: async (event) => {
		const purchase = purchaseOf(await event.request.formData());
		if (!purchase) return fail(400, { message: m.plan_pick() });
		const quoted = await quotePlan(event, purchase);
		return quoted.ok ? { quote: quoted.data } : refused(quoted);
	},
	checkout: async (event) => {
		const purchase = purchaseOf(await event.request.formData());
		if (!purchase) return fail(400, { message: m.plan_pick() });
		const started = await buyPlan(event, purchase);
		return started.ok ? { url: started.url } : refused(started);
	},
	autoRenew: async (event) => {
		const saved = await setAutoRenew(event, field(await event.request.formData(), 'on') === 'true');
		return saved.ok ? { autoRenew: saved.data.auto_renew } : fail(saved.status, { message: m.general_save_failed() });
	},
	cancelPayment: async (event) => {
		const cancelled = await cancelPayment(event, field(await event.request.formData(), 'id'));
		return cancelled.ok ? { cancelled: true } : fail(cancelled.status, { message: m.plan_payment_cancel_failed() });
	},
};
