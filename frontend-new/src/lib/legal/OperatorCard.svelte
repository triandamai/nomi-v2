<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { LegalLang } from './links';

	type Props = { lang: LegalLang };
	let { lang }: Props = $props();
	const locale = $derived({ locale: lang });
	const rows = $derived([
		{ label: m.legal_operator_company({}, locale), value: m.legal_operator_name({}, locale), phone: m.legal_operator_company_line({}, locale) },
		{ label: m.legal_operator_nib({}, locale), value: m.legal_operator_nib_value({}, locale), phone: null },
		{ label: m.legal_operator_address({}, locale), value: m.legal_operator_address_value({}, locale), phone: m.legal_operator_address_value({}, locale) },
		{ label: m.legal_operator_contact({}, locale), value: m.legal_operator_contact_value({}, locale), phone: 'legal@nomi.build' },
	]);
</script>

<section aria-label={m.legal_operator({}, locale)} class="op-card">
	<h2 class="op-eyebrow">{m.legal_operator({}, locale)}</h2>
	<dl class="op-list">
		{#each rows as row (row.label)}
			<div class="op-row" data-desktop-only={row.phone ? undefined : ''}>
				<dt class="op-term">{row.label}</dt>
				<dd class="op-value">
					<span class="op-val-desktop">{row.value}</span>
					{#if row.phone}
						<span class="op-val-mobile">{row.phone}</span>
					{/if}
				</dd>
			</div>
		{/each}
	</dl>
</section>

<style>
	.op-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 20px 22px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.op-eyebrow {
		margin: 0;
		font-family: var(--nm-mono);
		font-size: 11px;
		font-weight: 500;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.op-list {
		display: flex;
		flex-direction: column;
		margin: 0;
	}

	.op-row {
		display: grid;
		grid-template-columns: 152px minmax(0, 1fr);
		gap: 16px;
		padding: 12px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.op-row:last-child {
		padding-bottom: 2px;
		border-bottom: 0;
	}

	.op-term {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.op-value {
		margin: 0;
		min-width: 0;
		font-size: 14px;
		line-height: 1.55;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.op-val-mobile {
		display: none;
	}

	@media (max-width: 640px) {
		.op-card {
			padding: 16px 18px;
		}

		.op-row {
			grid-template-columns: minmax(0, 1fr);
			gap: 2px;
			padding: 10px 0;
		}

		.op-row[data-desktop-only] {
			display: none;
		}

		.op-term {
			font-size: 12px;
		}

		.op-val-desktop {
			display: none;
		}

		.op-val-mobile {
			display: inline;
		}
	}
</style>
