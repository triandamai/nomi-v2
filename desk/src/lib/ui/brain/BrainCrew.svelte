<script lang="ts">
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { CREW_ROSTER, CUSTOM_CREW_NOTES, type CrewMemberDoc } from '$lib/domain/brain';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';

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

<div class="flex flex-col gap-8">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<FilterTabs label="Crew group" options={GROUP_OPTIONS} bind:value={group} />
		<span class="font-mono text-label text-text-3">{visible.length} of {CREW_ROSTER.length} built-in agents</span>
	</div>

	<div class="grid gap-3 md:grid-cols-2">
		{#each visible as member (member.id)}
			<article class="flex flex-col gap-2.5 rounded-md border border-border bg-surface p-4">
				<div class="flex items-start justify-between gap-2">
					<div class="flex items-center gap-2.5">
						<span
							aria-hidden="true"
							class="inline-flex size-6 shrink-0 items-center justify-center rounded-sm font-mono text-label font-semibold"
							style:background-color={`var(${member.bgVar})`}
							style:color={`var(${member.inkVar})`}
							style:border={`1px solid var(${member.colorVar})`}
						>
							{member.name.slice(0, 1)}
						</span>
						<div class="min-w-0">
							<div class="flex flex-wrap items-center gap-2">
								<h3 class="text-ui font-semibold text-text">{member.name}</h3>
								<code class="font-mono text-label text-text-3">{member.agentType}</code>
							</div>
							<div class="font-mono text-label text-text-3">{member.crate}</div>
						</div>
					</div>
					<Pill tone={member.group === 'builder' ? 'go' : member.group === 'core' ? 'info' : 'muted'} label={member.group} />
				</div>

				<p class="text-ui leading-normal text-text-2">{member.role}</p>

				<ul class="flex flex-wrap gap-1.5">
					{#each member.capabilities as cap (cap)}
						<li class="rounded-xs bg-surface-2 px-1.5 py-0.5 text-caption text-text-2">{cap}</li>
					{/each}
				</ul>

				<div class="mt-auto border-t border-border pt-2 text-caption text-text-3">
					<span class="font-mono text-label tracking-label uppercase">Approval:</span> {member.approvalPolicy}
				</div>
			</article>
		{/each}
	</div>

	<Section title="Personal & dynamic crew" sub="User-extensible agents with soul.md and SKILL.md">
		<div class="rounded-md border border-border bg-surface p-4">
			<ul class="flex flex-col gap-2 text-ui leading-normal text-text-2">
				{#each CUSTOM_CREW_NOTES as note (note)}
					<li class="flex gap-2">
						<span aria-hidden="true" class="mt-2 size-1.25 shrink-0 rounded-full bg-accent"></span>
						<span>{note}</span>
					</li>
				{/each}
			</ul>
		</div>
	</Section>
</div>
