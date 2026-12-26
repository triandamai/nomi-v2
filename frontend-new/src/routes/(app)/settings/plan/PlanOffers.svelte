<script lang="ts">
	import { Check, Folder, Gauge, Globe, Image, Layers, UserPlus, Users } from '@lucide/svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import type { PlanOffer, PlansForUser, PlanTerm } from '$lib/adapters/api';
	import { planChoice } from '$lib/settings/checkout';
	import { rupiah } from '$lib/settings/plan';
	import { planIncludes, planPrice, type PlanLine } from '$lib/settings/planOffers';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';

	type Props = { offers: PlansForUser; plans: PlanOffer[]; terms: PlanTerm[]; onpick: (plan: PlanOffer, months: string) => void };
	let { offers, plans, terms, onpick }: Props = $props();

	const ICONS: Record<PlanLine['kind'], typeof Check> = { tokens: Gauge, pictures: Image, projects: Layers, storage: Folder, people: Users, crew: UserPlus, domain: Globe, extra: Check };
	const CREWS: CrewId[][] = [['nomi'], ['koda', 'nomi', 'sora'], ['dana', 'koda', 'nomi', 'sora', 'kala']];
	const ONE_MONTH: PlanTerm = { id: 'month', months: 1, discount_percent: 0 };

	const lengths = $derived(terms.length ? terms : [ONE_MONTH]);
	let months = $state('1');
	const term = $derived(lengths.find((one) => String(one.months) === months) ?? lengths[0]);

	let joined = $state<string[]>([]);
	let joining = $state<string | null>(null);
	let failed = $state<string>();
	const theirs = $derived(plans.find((plan) => plan.id === offers.current_plan_id));
	const cards = $derived(
		plans
			.filter((plan) => !plan.is_default)
			.map((plan, index) => ({
				plan,
				crew: CREWS[Math.min(index, CREWS.length - 1)],
				price: planPrice(plan, term),
				choice: planChoice(
					{ ...plan, price_idr: plan.price_idr ?? null },
					{ currentId: offers.current_plan_id, currentTokens: theirs?.monthly_tokens ?? null, onFree: theirs?.is_default ?? false, waitlist: [...(offers.waitlist ?? []), ...joined], checkoutAvailable: offers.checkout_available ?? false },
				),
			})),
	);
	const open = $derived(cards.filter((card) => card.choice === 'buy'));
	const best = $derived(open[Math.floor(open.length / 2)]?.plan.id);

	async function join(plan: PlanOffer) {
		joining = plan.id;
		const answer = await settingsAction('/settings/plan', 'waitlist', { plan: plan.id });
		joining = null;
		failed = answer.ok ? undefined : answer.problem?.message;
		if (answer.ok) joined = [...joined, plan.id];
	}
</script>

{#if cards.length}
	<section class="po" aria-labelledby="po-title">
		<header>
			<h2 id="po-title">{m.plan_offers()}</h2>
			{#if lengths.length > 1 && cards.some((card) => card.price)}
				<Segmented
					size="sm"
					role="radiogroup"
					ariaLabel={m.plan_pay_for()}
					options={lengths.map((one) => ({ value: String(one.months), label: one.discount_percent ? m.plan_term_short({ months: one.months, percent: one.discount_percent }) : one.months === 1 ? m.plan_term_one() : m.plan_term({ months: one.months }) }))}
					value={String(term.months)}
					onchange={(value) => (months = value)}
				/>
			{/if}
		</header>
		<ul class="po-cards">
			{#each cards as { plan, crew, price, choice } (plan.id)}
				<li class="po-card" data-best={plan.id === best}>
					<div class="po-crew" aria-hidden="true">{#each crew as agent (agent)}<Mascot {agent} size={32} live />{/each}</div>
					<div class="po-about">
						<div class="po-name"><h3>{plan.name}</h3>{#if plan.promo_label}<Badge>{plan.promo_label}</Badge>{/if}</div>
						<div class="po-price">
							{#if price}
								<p><strong>{rupiah(price.month)}</strong> {m.plan_a_month()}</p>
								{#if term.months > 1}<p class="po-quiet">{m.plan_billed_once({ amount: rupiah(price.total), months: term.months })}</p>{:else if price.before}<p class="po-quiet"><s>{rupiah(price.before)}</s></p>{/if}
							{:else}
								<p><strong>{m.plan_coming_soon()}</strong></p>
							{/if}
						</div>
					</div>
					{#if choice === 'theirs'}<Button width="full" disabled>{m.plan_yours_tag()}</Button>
					{:else if choice === 'buy'}<Button width="full" variant={plan.id === best ? 'primary' : 'secondary'} onclick={() => onpick(plan, String(term.months))}>{m.plan_choose_name({ name: plan.name })}</Button>
					{:else if choice === 'waitlist'}<Button width="full" loading={joining === plan.id} onclick={() => void join(plan)}>{m.plan_join_waitlist()}</Button>
					{:else if choice === 'waiting'}<Button width="full" disabled>{m.plan_on_waitlist()}</Button>
					{:else if choice === 'closed'}<Button width="full" disabled>{m.plan_choose_name({ name: plan.name })}</Button>{/if}
					<ul class="po-lines">
						{#each planIncludes(plan) as line, index (line.key ?? `${line.kind}-${index}`)}<li><Icon icon={ICONS[line.kind]} size={16} /><span>{line.text}</span></li>{/each}
					</ul>
				</li>
			{/each}
		</ul>
		{#if cards.some((card) => card.choice === 'closed')}<p class="po-quiet">{m.plan_payments_closed()}</p>{/if}
		{#if failed}<p class="po-failed" role="alert">{failed}</p>{/if}
	</section>
{/if}

<style>
	.po {
		display: flex;
		flex-direction: column;
		gap: 20px;
		container-type: inline-size;
	}

	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	h2,
	h3,
	p,
	ul {
		margin: 0;
		padding: 0;
	}

	ul {
		list-style: none;
	}

	h2,
	h3 {
		font-size: 16px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	.po-cards {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 12px;
	}

	.po-card {
		display: grid;
		grid-row: span 4;
		grid-template-rows: subgrid;
		align-items: start;
		row-gap: 24px;
		padding: 24px 20px 28px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}

	.po-card[data-best='true'] {
		border-color: var(--nv-accent);
	}

	.po-crew {
		display: flex;
		align-items: center;
		margin-block: -4px -14px;
		margin-inline-start: -4px;
	}

	.po-crew > :global(* + *) {
		margin-inline-start: -8px;
	}

	.po-about {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.po-name {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.po-price {
		display: grid;
		gap: 4px;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.po-price strong {
		font-size: 20px;
		font-weight: var(--nv-weight-medium);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.po-quiet {
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.po-lines {
		grid-row: 4;
		display: flex;
		flex-direction: column;
		gap: 14px;
		font-size: 13px;
		line-height: 1.35;
		color: var(--nv-text-2);
	}

	.po-lines li {
		display: flex;
		align-items: flex-start;
		gap: 10px;
	}

	.po-failed {
		font-size: 13px;
		color: var(--nv-danger);
	}

	@container (max-width: 480px) {
		.po-cards {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
