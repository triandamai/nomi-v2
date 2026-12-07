<script lang="ts">
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { CREW_ROSTER, CUSTOM_CREW_NOTES, type CrewMemberDoc } from '$lib/domain/brain';

	let group = $state('all');
	const GROUP_OPTIONS = [
		{ value: 'all', label: 'All 12' },
		{ value: 'core', label: 'Core' },
		{ value: 'builder', label: 'App builders' },
		{ value: 'specialist', label: 'Specialists' },
	];

	const visible = $derived<CrewMemberDoc[]>(
		group === 'all' ? CREW_ROSTER : CREW_ROSTER.filter((c) => c.group === group),
	);
</script>

<div class="flex flex-col gap-10">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div class="max-w-full overflow-x-auto">
			<FilterTabs label="Crew group" options={GROUP_OPTIONS} bind:value={group} />
		</div>
		<span class="font-mono text-label text-text-3 tabular-nums">{visible.length} of {CREW_ROSTER.length} built-in agents</span>
	</div>

	<div class="grid gap-3 md:grid-cols-2">
		{#each visible as member (member.id)}
			<article
				class="flex flex-col gap-3 rounded-md border border-border border-l-2 bg-surface p-4"
				style:border-left-color={`var(${member.colorVar})`}
			>
				<div class="flex items-start justify-between gap-2">
					<div class="flex items-center gap-2.5">
						<span
							aria-hidden="true"
							class="inline-flex size-6 shrink-0 items-center justify-center rounded-sm font-mono text-label font-semibold"
							style:background-color={`var(${member.bgVar})`}
							style:color={`var(${member.inkVar})`}
						>
							{member.name.slice(0, 1)}
						</span>
						<div class="min-w-0">
							<div class="flex flex-wrap items-baseline gap-2">
								<h3 class="text-ui font-medium text-text">{member.name}</h3>
								<code class="font-mono text-label text-text-3">{member.agentType}</code>
							</div>
							<div class="font-mono text-label text-text-3">{member.crate}</div>
						</div>
					</div>
					<span class="font-mono text-label text-text-3 uppercase">{member.group}</span>
				</div>

				<p class="text-caption leading-relaxed text-text-2">{member.role}</p>

				<ul class="flex flex-wrap gap-1.5">
					{#each member.capabilities as cap (cap)}
						<li class="rounded-xs border border-border bg-bg px-1.5 py-0.5 text-caption text-text-2">{cap}</li>
					{/each}
				</ul>

				<div class="mt-auto border-t border-border pt-2.5 text-caption text-text-3">
					<span class="font-mono text-label tracking-label uppercase">Approval:</span> {member.approvalPolicy}
				</div>
			</article>
		{/each}
	</div>

	<section class="flex flex-col gap-3 border-t border-border pt-8">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Personal & dynamic crew</h2>
			<p class="text-ui text-text-3">User-extensible agents configured via soul.md and SKILL.md.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each CUSTOM_CREW_NOTES as note, idx (note)}
				<li class="flex gap-4 px-4 py-3 text-ui leading-normal text-text-2">
					<span class="font-mono text-label text-text-3 tabular-nums">0{idx + 1}</span>
					<span>{note}</span>
				</li>
			{/each}
		</ol>
	</section>
</div>
