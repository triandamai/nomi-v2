<script lang="ts">
	import { untrack } from 'svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import type { PlanOffer, PlanQuote, PlanTerm } from '$lib/adapters/api';
	import { rupiah } from '$lib/settings/plan';
	import Button from '$lib/ui/primitives/Button.svelte';
	import ChoiceChips from '$lib/ui/primitives/ChoiceChips.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';

	type Props = { plan: PlanOffer | null; length: string; terms: PlanTerm[]; onclose: () => void };
	let { plan: picked, length, terms, onclose }: Props = $props();

	const PATH = '/settings/plan';

	let months = $state('1');
	let code = $state('');
	let applied = $state('');
	let quote = $state<PlanQuote | null>(null);
	let failed = $state<{ field?: string; message: string }>();
	let paying = $state(false);
	let asked = 0;

	const lengths = $derived(
		(terms.length ? terms : [{ id: 'month', months: 1, discount_percent: 0 }]).map((term) => ({
			value: String(term.months),
			label: term.discount_percent ? m.plan_term_off({ months: term.months, percent: term.discount_percent }) : term.months === 1 ? m.plan_term_one() : m.plan_term({ months: term.months }),
		})),
	);
	const lines = $derived(
		quote
			? [
					{ label: m.plan_line_base(), amount: quote.base_amount },
					{ label: m.plan_line_promo(), amount: -quote.promo_discount },
					{ label: m.plan_line_term(), amount: -quote.term_discount },
					{ label: m.plan_line_coupon(), amount: -quote.coupon_discount },
					{ label: m.plan_line_referral(), amount: -quote.referral_discount },
				].filter((line) => line.amount !== 0)
			: [],
	);
	async function price() {
		if (!picked) return;
		const turn = ++asked;
		const answer = await settingsAction(PATH, 'quote', { plan: picked.id, months, code: applied });
		if (turn !== asked) return;
		if (answer.ok) {
			quote = answer.data.quote as PlanQuote;
			failed = undefined;
			return;
		}
		failed = answer.problem;
		if (answer.problem?.field === 'code' && applied) {
			applied = '';
			const said = failed;
			await price();
			failed = said;
		}
	}

	function begin() {
		months = length;
		code = '';
		applied = '';
		quote = null;
		failed = undefined;
		void price();
	}

	function close() {
		if (!paying) onclose();
	}

	async function pay() {
		if (!picked || !quote) return;
		paying = true;
		const answer = await settingsAction(PATH, 'checkout', { plan: picked.id, months, code: applied });
		if (answer.ok) return location.assign(answer.data.url as string);
		paying = false;
		failed = answer.problem;
	}

	$effect(() => {
		if (picked) untrack(begin);
	});
</script>

<Dialog open={picked !== null} title={picked?.name ?? ''} size="md" onclose={close}>
	<div class="pd">
		{#if lengths.length > 1}
			<ChoiceChips name="months" label={m.plan_pay_for()} options={lengths} bind:value={months} onchange={() => void price()} />
		{/if}
		<form
			class="pd-code"
			onsubmit={(event) => {
				event.preventDefault();
				applied = code.trim();
				void price();
			}}
		>
			<Input label={m.plan_code()} autocomplete="off" bind:value={code} error={failed?.field === 'code' ? failed.message : undefined} />
			<Button type="submit" disabled={!code.trim() || code.trim() === applied}>{m.plan_code_apply()}</Button>
		</form>
		<dl aria-live="polite" aria-busy={!quote}>
			{#each lines as line (line.label)}
				<div><dt>{line.label}</dt><dd>{line.amount < 0 ? '−' : ''}{rupiah(Math.abs(line.amount))}</dd></div>
			{/each}
			<div class="pd-total"><dt>{m.plan_total()}</dt><dd>{quote ? rupiah(quote.amount) : '…'}</dd></div>
		</dl>
		{#if failed && failed.field !== 'code'}<p class="pd-failed" role="alert">{failed.message}</p>{:else}<p class="pd-quiet">{m.plan_pay_note()}</p>{/if}
	</div>
	{#snippet footer()}
		<Button disabled={paying} onclick={close}>{m.action_cancel()}</Button>
		<Button variant="primary" loading={paying} disabled={!quote} onclick={pay}>{quote ? m.plan_pay({ amount: rupiah(quote.amount) }) : m.plan_total()}</Button>
	{/snippet}
</Dialog>

<style>
	.pd {
		display: flex;
		flex-direction: column;
		gap: 20px;
	}

	.pd-code {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 8px;
	}

	.pd-code > :global(.nv-btn) {
		margin-top: 25px;
	}

	dl {
		display: flex;
		margin: 0;
		flex-direction: column;
		gap: 8px;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	dl div {
		display: flex;
		justify-content: space-between;
		gap: 16px;
	}

	dd {
		margin: 0;
		font-variant-numeric: tabular-nums;
	}

	.pd-total {
		padding-top: 4px;
		font-size: var(--nv-text-md);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
	}

	.pd-quiet {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.pd-failed {
		color: var(--nv-danger);
	}
</style>
