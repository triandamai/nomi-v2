<script lang="ts">
	import { Ellipsis } from '@lucide/svelte';
	import { invalidate, refreshInBackground, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock } from '$lib/clock';
	import { dayKey } from '$lib/chat/dates';
	import { crewOf, formatTokens } from '$lib/adapters/shell';
	import { CREW } from '$lib/ds/agents/crew';
	import type { PlanOffer, PlanPayment } from '$lib/adapters/api';
	import { dayMonth } from '$lib/settings/profile';
	import { allowance, rupiah, usageByCrew, usd } from '$lib/settings/plan';
	import { paymentOutcome } from '$lib/settings/checkout';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import PlanDialog from './PlanDialog.svelte';
	import PlanOffers from './PlanOffers.svelte';

	let { data } = $props();

	const PATH = '/settings/plan';
	const POLL_MS = 2_500;
	const MOST_POLLS = 12;
	const language = getLocale();
	const time = clock();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const shortDate = (at: string) => dayMonth(new Date(at), language, true);

	const usage = $derived(data.usage);
	const today = $derived(dayKey(time.now, usage.timezone));
	const allowed = $derived(allowance(usage, today));
	const thisMonth = $derived(usage.month === usage.current_month);
	const used = $derived(Math.round(allowed.used * 100));
	const plans = $derived((data.plans?.plans ?? []).filter((plan) => plan.is_active).toSorted((a, b) => a.sort_order - b.sort_order));

	const crew = $derived(
		usageByCrew(usage.by_crew ?? []).map((row) => {
			const agent = row.agent_type ? crewOf(row.agent_type) : undefined;
			const known = CREW.find((one) => one.id === agent)?.name;
			return { ...row, agent, name: row.agent_type ? (known ?? row.agent_type.charAt(0).toUpperCase() + row.agent_type.slice(1).replaceAll('_', ' ')) : m.plan_by_crew_rest() };
		}),
	);

	let buying = $state<PlanOffer | null>(null);
	let length = $state('1');

	const savedRenew = $derived(data.subscription?.auto_renew ?? false);
	let renew = $derived(savedRenew);
	async function changeRenew(on: boolean) {
		renew = on;
		const answer = await settingsAction(PATH, 'autoRenew', { on: String(on) });
		if (!answer.ok) {
			renew = savedRenew;
			return void toasts.show({ kind: 'error', title: answer.problem?.message ?? m.general_save_failed() });
		}
		await invalidate('app:plan');
	}

	let cancelling = $state<PlanPayment | null>(null);
	let busy = $state(false);
	let failed = $state<string>();
	async function cancelPayment() {
		if (!cancelling) return;
		busy = true;
		const answer = await settingsAction(PATH, 'cancelPayment', { id: cancelling.id });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		cancelling = null;
		await invalidate('app:plan');
	}
	const STATUS: Record<string, () => string> = { paid: m.plan_status_paid, pending: m.plan_status_pending, expired: m.plan_status_expired, failed: m.plan_status_failed, cancelled: m.plan_status_cancelled };

	const returned = $derived(data.payment ? { ...data.payment, ...paymentOutcome(data.payment) } : null);
	const outcome = $derived.by(() => {
		if (!returned) return '';
		const plan = returned.plan_name;
		if (returned.status === 'paid') return returned.period_end ? m.payment_paid_until({ plan, date: shortDate(returned.period_end) }) : m.payment_paid({ plan });
		if (returned.status === 'pending') return m.payment_pending({ plan });
		if (returned.status === 'failed') return m.payment_failed({ plan });
		return returned.status === 'cancelled' ? m.payment_cancelled({ plan }) : m.payment_expired({ plan });
	});
	const waitingFor = $derived(returned?.status === 'pending' ? returned.id : null);
	const paidNow = $derived(returned?.status === 'paid' ? returned.id : null);
	$effect(() => {
		if (paidNow) void invalidate('app:shell');
	});
	$effect(() => {
		if (!waitingFor) return;
		let polls = 0;
		const timer = setInterval(() => {
			polls += 1;
			if (polls >= MOST_POLLS) clearInterval(timer);
			void refreshInBackground('app:plan');
		}, POLL_MS);
		return () => clearInterval(timer);
	});

	const returnHref = $derived(settingsPage.url.searchParams.has('payment') ? returned?.invoice_url : null);
</script>

<svelte:head><title>{m.settings_plan()} · {m.app_name()}</title></svelte:head>

{#snippet amount(row: { tokens: number; spend_usd: number })}
	<span class="pl-amount">{m.plan_row_usage({ tokens: formatTokens(row.tokens) })}{#if row.spend_usd > 0}<span>{usd(row.spend_usd)}</span>{/if}</span>
{/snippet}

<SettingsScreen title={m.settings_plan()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	{#if returned}
		<div class="pl-returned" data-kind={returned.kind} role="status">
			<p>{outcome}</p>
			{#if returned.open && returnHref}<Button size="sm" href={returnHref}>{m.payment_open()}</Button>{/if}
		</div>
	{/if}

	<section class="pl-now" aria-labelledby="pl-now-title">
		<h2 id="pl-now-title">{m.plan_usage_of({ plan: usage.plan.name })}</h2>
		<div class="pl-figures">
			<p class="pl-share"><strong>{used}%</strong> {m.plan_used_word()}</p>
			<p>{m.plan_used_of({ used: formatTokens(usage.tokens_used), allowance: formatTokens(usage.plan.monthly_tokens) })}{#if thisMonth}{' · '}{m.usage_resets({ date: dayMonth(new Date(`${allowed.resets}T00:00:00Z`), language) })}{/if}</p>
		</div>
		<div class="pl-track" role="meter" aria-label={m.plan_allowance()} aria-valuemin={0} aria-valuemax={100} aria-valuenow={used} aria-valuetext={m.plan_used_of({ used: formatTokens(usage.tokens_used), allowance: formatTokens(usage.plan.monthly_tokens) })}><span data-full={used >= 100} style:transform="scaleX({allowed.used})"></span></div>
		<p>{m.plan_own_key_free()} <a href="/settings/models">{m.plan_own_key_link()}</a></p>
		{#if data.subscription?.lapsed}<p>{m.plan_lapsed({ plan: usage.plan.name })}</p>{/if}
	</section>

	{#if data.subscription?.paid_until && !data.subscription.lapsed}
		<SettingsGroup>
			<SettingRow title={m.plan_paid_until()}>{#snippet control()}<span class="pl-quiet">{shortDate(data.subscription!.paid_until!)}</span>{/snippet}</SettingRow>
			<SettingRow title={m.plan_renew()} hint={m.plan_renew_hint()}>{#snippet control()}<Switch label={m.plan_renew()} checked={renew} onchange={(on) => void changeRenew(on)} />{/snippet}</SettingRow>
		</SettingsGroup>
	{/if}

	{#if data.plans}<PlanOffers offers={data.plans} {plans} terms={data.terms} onpick={(plan, months) => ((length = months), (buying = plan))} />{/if}

	{#if crew.length}
		<SettingsGroup title={m.plan_by_crew()}>
			{#each crew as row (row.agent_type)}
				<SettingRow title={row.name} hint={row.agent_type ? undefined : m.plan_by_crew_rest_hint()}>
					{#snippet media()}{#if row.agent}<Mascot agent={row.agent} size={32} />{:else if row.agent_type}<Face name={row.name} />{:else}<span class="pl-rest"><Icon icon={Ellipsis} size={18} /></span>{/if}{/snippet}
					{#snippet control()}{@render amount(row)}{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}

	{#if usage.by_model.length}
		<SettingsGroup title={m.plan_by_model()} note={usage.spend_usd > 0 ? m.plan_spend_note() : undefined}>
			{#snippet action()}<Button size="sm" variant="ghost" href={data.csv} download>{m.plan_export()}</Button>{/snippet}
			{#each usage.by_model as row, index (index)}
				<SettingRow title={row.label} hint={row.source === 'own_key' ? m.plan_source_own() : undefined}>{#snippet control()}{@render amount(row)}{/snippet}</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}

	{#if data.payments.length}
		<SettingsGroup title={m.plan_payments()}>
			{#each data.payments as payment (payment.id)}
				{@const pending = payment.status === 'pending'}
				<SettingRow
					title={payment.term_months === 1 ? m.plan_payment_month({ plan: payment.plan_name }) : m.plan_payment_months({ plan: payment.plan_name, months: payment.term_months })}
					hint={[(STATUS[payment.status] ?? STATUS.pending)(), shortDate(payment.paid_at ?? payment.created_at), payment.payment_method].filter(Boolean).join(' · ')}
				>
					{#snippet control()}
						<span class="pl-amount">{rupiah(payment.amount)}</span>
						{#if pending}
							<Button size="sm" variant="ghost" onclick={() => ((failed = undefined), (cancelling = payment))}>{m.action_cancel()}</Button>
							{#if paymentOutcome(payment).open && payment.invoice_url}<Button size="sm" variant="primary" href={payment.invoice_url}>{m.plan_payment_open()}</Button>{/if}
						{/if}
					{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}
</SettingsScreen>

<PlanDialog plan={buying} {length} terms={data.terms} onclose={() => (buying = null)} />

<ConfirmDialog
	open={cancelling !== null}
	title={m.plan_payment_cancel()}
	body={m.plan_payment_cancel_body({ plan: cancelling?.plan_name ?? '' })}
	confirm={m.plan_payment_cancel()}
	cancel={m.plan_payment_keep()}
	danger
	{busy}
	error={failed}
	onconfirm={cancelPayment}
	onclose={() => (cancelling = null)}
/>

<style>
	h2,
	p {
		margin: 0;
	}

	p,
	.pl-quiet {
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.pl-returned {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 12px 16px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
	}

	.pl-returned p {
		color: var(--nv-text);
	}

	.pl-returned[data-kind='success'] {
		border-color: var(--nv-accent);
	}

	.pl-returned[data-kind='error'] {
		border-color: var(--nv-danger);
	}

	.pl-now {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.pl-now h2 {
		font-size: 16px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	.pl-figures {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 4px 16px;
		font-variant-numeric: tabular-nums;
	}

	.pl-share {
		font-size: 16px;
	}

	.pl-share strong {
		font-size: 32px;
		font-weight: var(--nv-weight-medium);
		line-height: 1.1;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.pl-now a {
		color: var(--nv-text);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.pl-track {
		height: 8px;
		overflow: hidden;
		border-radius: 999px;
		background: var(--nv-surface-2);
	}

	.pl-track span {
		display: block;
		height: 100%;
		border-radius: inherit;
		background: var(--nv-accent);
		transform-origin: left;
	}

	.pl-track span[data-full='true'] {
		background: var(--nv-danger);
	}

	.pl-rest {
		display: inline-flex;
		width: 32px;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.pl-amount {
		display: inline-flex;
		gap: 12px;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		color: var(--nv-text-2);
	}

	.pl-amount span {
		min-width: 48px;
		text-align: end;
		color: var(--nv-text-3);
	}
</style>
