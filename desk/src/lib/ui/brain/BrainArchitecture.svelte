<script lang="ts">
	import { TURN_LIFECYCLE, WORKSPACES } from '$lib/domain/brain';
</script>

<div class="flex flex-col gap-12">
	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Monorepo workspaces</h2>
			<p class="text-ui text-text-3">Five active surfaces in origin/main (v0.1.36).</p>
		</div>
		<div class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each WORKSPACES as ws (ws.path)}
				<article class="flex flex-col gap-2.5 p-5">
					<div class="flex flex-wrap items-baseline justify-between gap-2">
						<div class="flex flex-wrap items-baseline gap-2.5">
							<code class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-caption font-medium text-text">{ws.path}</code>
							<h3 class="text-body font-medium text-text">{ws.name}</h3>
						</div>
						<span class="font-mono text-label text-text-3">Port {ws.port}</span>
					</div>
					<div class="font-mono text-label text-text-3">{ws.stack} · Deploy: {ws.deployTarget}</div>
					<p class="text-ui leading-relaxed text-text-2">{ws.summary}</p>
					<ul class="mt-1 flex flex-col gap-1.5 text-caption leading-normal text-text-3">
						{#each ws.highlights as item (item)}
							<li class="flex gap-2.5">
								<span aria-hidden="true" class="mt-1.5 size-1 shrink-0 rounded-full bg-text-3"></span>
								<span>{item}</span>
							</li>
						{/each}
					</ul>
				</article>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Turn & realtime lifecycle</h2>
			<p class="text-ui text-text-3">How every user message flows from HTTP ingest to live WebSocket streaming.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each TURN_LIFECYCLE as item (item.step)}
				<li class="flex items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 font-mono text-label text-text tabular-nums">{item.step}</span>
					<div class="min-w-0 flex-1">
						<div class="text-ui font-medium text-text">{item.label}</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{item.detail}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>
</div>
