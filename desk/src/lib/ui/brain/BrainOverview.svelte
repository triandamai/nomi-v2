<script lang="ts">
	import { ShieldAlert } from '@lucide/svelte';
	import { NOMI_DOMAINS, PRODUCT_OVERVIEW } from '$lib/domain/brain';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';
</script>

<div class="flex flex-col gap-8">
	<div class="grid gap-3 md:grid-cols-3">
		<div class="rounded-md border border-border bg-surface p-4">
			<div class="font-mono text-label tracking-label text-text-3 uppercase">Core promise</div>
			<p class="mt-2 text-body font-medium text-text">{PRODUCT_OVERVIEW.promise}</p>
			<p class="mt-1.5 text-caption leading-normal text-text-2">{PRODUCT_OVERVIEW.positioning}</p>
		</div>
		<div class="rounded-md border border-border bg-surface p-4">
			<div class="font-mono text-label tracking-label text-text-3 uppercase">Target users</div>
			<p class="mt-2 text-ui leading-normal text-text">{PRODUCT_OVERVIEW.audience}</p>
			<p class="mt-1.5 text-caption text-text-3">{PRODUCT_OVERVIEW.languages}</p>
		</div>
		<div class="rounded-md border border-border bg-surface p-4">
			<div class="font-mono text-label tracking-label text-text-3 uppercase">Legal operator</div>
			<p class="mt-2 text-ui font-medium text-text">{PRODUCT_OVERVIEW.operator.entity}</p>
			<p class="mt-1 font-mono text-caption text-text-2">NIB {PRODUCT_OVERVIEW.operator.nib} · {PRODUCT_OVERVIEW.operator.legalEmail}</p>
			<p class="mt-1 text-caption text-text-3">{PRODUCT_OVERVIEW.operator.address} · Min age {PRODUCT_OVERVIEW.operator.minimumAge}</p>
		</div>
	</div>

	<div class="flex items-start gap-3 rounded-md border border-warning bg-warning-bg p-4">
		<span class="mt-0.5 shrink-0 text-warning"><ShieldAlert size={16} strokeWidth={1.5} /></span>
		<div class="flex min-w-0 flex-1 flex-col gap-1">
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-ui font-medium text-text">External stealth naming rule</span>
				<span class="font-mono text-label text-warning">{PRODUCT_OVERVIEW.stealthRule.source}</span>
			</div>
			<p class="text-ui leading-normal text-text-2">{PRODUCT_OVERVIEW.stealthRule.rule}</p>
			<div class="mt-1.5 flex flex-wrap gap-1.5">
				{#each PRODUCT_OVERVIEW.stealthRule.forbiddenNames as name (name)}
					<code class="rounded-xs border border-border-strong bg-surface px-1.5 py-0.5 font-mono text-label text-text">{name}</code>
				{/each}
			</div>
		</div>
	</div>

	<Section title="Domains & surfaces" sub="Verified hostnames across nomi.build">
		<div class="overflow-x-auto rounded-md border border-border bg-surface">
			<table class="w-full min-w-140 text-ui">
				<thead>
					<tr class="text-left font-mono text-label tracking-label text-text-3 uppercase">
						<th class="px-3 py-2 font-normal">Host</th>
						<th class="px-3 py-2 font-normal">Surface</th>
						<th class="px-3 py-2 font-normal">Visibility</th>
						<th class="px-3 py-2 font-normal">Role</th>
					</tr>
				</thead>
				<tbody>
					{#each NOMI_DOMAINS as d (d.host)}
						<tr class="border-t border-border">
							<td class="px-3 py-2.5 font-mono text-caption font-medium whitespace-nowrap text-text">{d.host}</td>
							<td class="px-3 py-2.5 whitespace-nowrap text-text">{d.surface}</td>
							<td class="px-3 py-2.5"><Pill tone={d.visibility === 'internal' ? 'warn' : 'go'} label={d.visibility} /></td>
							<td class="px-3 py-2.5 text-caption text-text-2">{d.notes}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</Section>
</div>
