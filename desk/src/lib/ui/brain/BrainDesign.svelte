<script lang="ts">
	import { DESIGN_RULES, DESIGN_TOKENS, SOURCE_OF_TRUTH_ORDER, UX_GATES } from '$lib/domain/brain';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';
</script>

<div class="flex flex-col gap-8">
	<Section title="Source of truth hierarchy" sub="When code and Nomi.pen disagree, Nomi.pen wins">
		<div class="overflow-hidden rounded-md border border-border bg-surface">
			{#each SOURCE_OF_TRUTH_ORDER as item (item.rank)}
				<div class="flex items-start gap-3 border-t border-border p-3.5 first:border-t-0">
					<span class="inline-flex size-5 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-label font-medium text-text">{item.rank}</span>
					<div class="min-w-0 flex-1">
						<div class="font-mono text-caption font-medium text-text">{item.source}</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{item.role}</p>
					</div>
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Three-gate /ship pipeline" sub="Enforced by .claude/hooks/require-ux-contract.sh">
		<div class="grid gap-3 md:grid-cols-5">
			{#each UX_GATES as step (step.gate)}
				<div class="flex flex-col gap-1.5 rounded-md border border-border bg-surface p-3.5">
					<div class="flex items-center justify-between gap-2">
						<span class="font-mono text-label font-medium text-accent">{step.gate}</span>
						<Pill tone="info" label={step.owner} />
					</div>
					<code class="font-mono text-label text-text-3">{step.artifact}</code>
					<p class="text-caption leading-normal text-text-2">{step.action}</p>
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Live design tokens" sub="light-dark() tokens shared from frontend-new/src/lib/ds/tokens/tokens.css">
		<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
			{#each DESIGN_TOKENS as tk (tk.token)}
				<div class="flex items-center gap-3 rounded-md border border-border bg-surface p-3">
					<span
						aria-hidden="true"
						class="size-8 shrink-0 rounded-sm border border-border-strong"
						style:background-color={`var(${tk.cssVar})`}
					></span>
					<div class="min-w-0 flex-1">
						<div class="font-mono text-caption font-medium text-text">{tk.token}</div>
						<div class="font-mono text-label text-text-3">{tk.light} / {tk.dark}</div>
						<div class="truncate text-caption text-text-2">{tk.role}</div>
					</div>
				</div>
			{/each}
		</div>
	</Section>

	<div class="grid gap-4 md:grid-cols-2">
		<Section title="Visual & honesty rules" sub="An instrument, not a toy">
			<div class="rounded-md border border-border bg-surface p-4 text-caption leading-normal text-text-2">
				<p class="text-ui text-text">{DESIGN_RULES.character}</p>
				<p class="mt-2">{DESIGN_RULES.typography}</p>
				<div class="mt-3 flex flex-wrap gap-1.5">
					{#each DESIGN_RULES.mandatoryStates as st (st)}
						<span class="rounded-xs bg-accent-bg px-1.5 py-0.5 font-mono text-label text-accent">{st}</span>
					{/each}
				</div>
				<ul class="mt-3 flex flex-col gap-1.5 border-t border-border pt-3">
					{#each DESIGN_RULES.honestyRules as rule (rule)}
						<li>· {rule}</li>
					{/each}
				</ul>
			</div>
		</Section>

		<Section title="Hard bans" sub="Never ship these in Nomi UI">
			<div class="rounded-md border border-border bg-surface p-4 text-caption leading-normal text-text-2">
				<ul class="flex flex-col gap-2">
					{#each DESIGN_RULES.bannedPatterns as item (item)}
						<li class="flex gap-2">
							<span aria-hidden="true" class="mt-1.5 size-1.25 shrink-0 rounded-full bg-danger"></span>
							<span>{item}</span>
						</li>
					{/each}
				</ul>
			</div>
		</Section>
	</div>
</div>
