<script lang="ts">
	import { TURN_LIFECYCLE, WORKSPACES } from '$lib/domain/brain';
	import Section from '$lib/ui/Section.svelte';
</script>

<div class="flex flex-col gap-8">
	<Section title="Monorepo workspaces" sub="Five active surfaces in origin/main (v0.1.36)">
		<div class="flex flex-col gap-3">
			{#each WORKSPACES as ws (ws.path)}
				<article class="rounded-md border border-border bg-surface p-4">
					<div class="flex flex-wrap items-baseline justify-between gap-2">
						<div class="flex flex-wrap items-baseline gap-2">
							<code class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-caption font-medium text-text">{ws.path}</code>
							<h3 class="text-ui font-semibold text-text">{ws.name}</h3>
						</div>
						<span class="font-mono text-label text-text-3">Port {ws.port}</span>
					</div>
					<div class="mt-1.5 font-mono text-label text-text-3">{ws.stack} · Deploy: {ws.deployTarget}</div>
					<p class="mt-2 text-ui leading-normal text-text-2">{ws.summary}</p>
					<ul class="mt-3 flex flex-col gap-1.5 border-t border-border pt-3 text-caption leading-normal text-text-2">
						{#each ws.highlights as item (item)}
							<li class="flex gap-2">
								<span aria-hidden="true" class="mt-1.5 size-1.25 shrink-0 rounded-full bg-text-3"></span>
								<span>{item}</span>
							</li>
						{/each}
					</ul>
				</article>
			{/each}
		</div>
	</Section>

	<Section title="Turn & realtime lifecycle" sub="How every chat message flows through Nomi">
		<div class="grid gap-3 md:grid-cols-2">
			{#each TURN_LIFECYCLE as item (item.step)}
				<div class="rounded-md border border-border bg-surface p-4">
					<div class="flex items-center gap-2">
						<span class="rounded-xs bg-accent-bg px-1.5 py-0.5 font-mono text-label font-medium text-accent">{item.step}</span>
						<h3 class="text-ui font-medium text-text">{item.label}</h3>
					</div>
					<p class="mt-2 text-caption leading-normal text-text-2">{item.detail}</p>
				</div>
			{/each}
		</div>
	</Section>
</div>
