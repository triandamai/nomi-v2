<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { LegalLang } from './links';

	// Legal / Document → Operator (R2dp5b): who runs Nomi closes every document and the hub. Surface,
	// border, radius 10, [16,18]: the mono label, 8, then rows of a 160 label (text-3) and the value,
	// 16 apart, [11,0] over a bottom stroke. On a phone (M6AtkZ, [14,16]) each row stacks its label
	// (12) over the value, and the company carries its NIB.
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

<section aria-label={m.legal_operator({}, locale)} class="flex flex-col rounded-md bg-surface px-4 py-3.5 outline -outline-offset-1 outline-border md:px-4.5 md:py-4">
	<h2 class="font-mono text-label tracking-label text-text-3 uppercase">{m.legal_operator({}, locale)}</h2>
	<dl class="flex flex-col md:pt-2">
		{#each rows as row (row.label)}
			<div class={['flex-col gap-0.5 border-b border-border pt-2.5 pb-2.25 md:flex md:flex-row md:gap-4 md:pt-2.75 md:pb-2.5', row.phone ? 'flex' : 'hidden']}>
				<dt class="w-40 shrink-0 text-caption text-text-3 md:text-ui">{row.label}</dt>
				<dd class="min-w-0 flex-1 text-ui text-text">
					<span class="hidden md:inline">{row.value}</span>
					<span class="md:hidden">{row.phone}</span>
				</dd>
			</div>
		{/each}
	</dl>
</section>
