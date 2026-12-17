<script lang="ts">
	import { ArrowRight, Plus, Search } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import { parseNomiFlow, routeToLivePath } from '$lib/flows/document';
	import type { FlowDomainMeta, FlowStoryRecord, StoryStatus } from '$lib/flows/types';

	type Props = {
		stories: FlowStoryRecord[];
		domains: FlowDomainMeta[];
		canWriteDisk: boolean;
		onopen: (storyId: string) => void;
		oncreateFlow: (story: FlowStoryRecord) => void;
	};

	let { stories, domains, canWriteDisk, onopen, oncreateFlow }: Props = $props();

	let filter = $state<'all' | 'captured' | 'designed' | 'building' | 'proposed'>('all');
	let query = $state('');

	const countsByStory = $derived.by(() => {
		const map = new Map<string, { frames: number; captured: number; edges: number }>();
		for (const s of stories) {
			if (!s.flowJson) continue;
			const parsed = parseNomiFlow(s.flowJson);
			map.set(s.id, {
				frames: parsed.frames.length,
				captured: parsed.capturedCount,
				edges: parsed.edges.length,
			});
		}
		return map;
	});

	const summary = $derived.by(() => {
		let withFlow = 0;
		let totalCaptured = 0;
		let totalFrames = 0;
		let totalEdges = 0;
		for (const c of countsByStory.values()) {
			withFlow += 1;
			totalCaptured += c.captured;
			totalFrames += c.frames;
			totalEdges += c.edges;
		}
		return { total: stories.length, withFlow, totalCaptured, totalFrames, totalEdges };
	});

	const visibleStories = $derived.by(() => {
		const q = query.trim().toLowerCase();
		return stories.filter((s) => {
			if (filter === 'captured' && (countsByStory.get(s.id)?.captured ?? 0) === 0) return false;
			if (filter === 'designed' && s.status !== 'designed') return false;
			if (filter === 'building' && s.status !== 'building') return false;
			if (filter === 'proposed' && s.status !== 'proposed') return false;
			if (!q) return true;
			return (
				s.id.toLowerCase().includes(q) ||
				s.title.toLowerCase().includes(q) ||
				s.userStory.toLowerCase().includes(q) ||
				s.routes.some((r) => r.toLowerCase().includes(q))
			);
		});
	});

	const grouped = $derived.by(() => {
		const map = new Map<string, FlowStoryRecord[]>();
		for (const story of visibleStories) {
			const list = map.get(story.domain) ?? [];
			list.push(story);
			map.set(story.domain, list);
		}
		const orderedIds = domains.length > 0 ? domains.map((d) => d.id) : [...map.keys()];
		return orderedIds
			.filter((id) => (map.get(id)?.length ?? 0) > 0)
			.map((id) => {
				const list = map.get(id) ?? [];
				const captured = list.filter((s) => (countsByStory.get(s.id)?.captured ?? 0) > 0).length;
				return {
					id,
					title: domains.find((d) => d.id === id)?.title ?? id,
					stories: list,
					captured,
				};
			});
	});

	function badgeTone(status: StoryStatus): 'neutral' | 'accent' | 'warn' | 'danger' | 'violet' {
		if (status === 'shipped') return 'accent';
		if (status === 'building') return 'warn';
		if (status === 'designed') return 'violet';
		return 'neutral';
	}

	function cleanRoutes(routes: string[]): string {
		if (routes.length === 0) return '/';
		return routes.map(routeToLivePath).join(', ');
	}
</script>

<div class="ov-scroll" data-nv-scroll>
	<div class="ov-doc">
		<header class="ov-header">
			<span class="ov-eyebrow">NOMI V4 · SCREENSHOT FLOWS</span>
			<h1 class="ov-title">User story flow documentation</h1>
			<p class="ov-lede">
				End-to-end v4 user flows synced with <code>docs/ux/flows/</code>. Every built story renders live-captured Dark &amp; Light screenshots inside connected <code>.flow.json</code> canvases.
			</p>

			<div class="ov-stats" aria-label="Flow coverage">
				<span class="ov-stat"><strong>{summary.total}</strong> stories</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat ov-stat-accent"><strong>{summary.totalCaptured}</strong> live screenshots</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat"><strong>{summary.withFlow}</strong> flow maps</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat"><strong>{summary.totalEdges}</strong> flow arrows</span>
			</div>
		</header>

		<div class="ov-toolbar">
			<div class="ov-search" data-nv-search-field>
				<Icon icon={Search} size={14} />
				<input
					type="search"
					bind:value={query}
					placeholder="Filter by story ID, title, or route…"
					aria-label="Filter user stories"
					class="ov-search-input"
				/>
			</div>

			<Segmented
				size="sm"
				ariaLabel="Filter stories by status"
				bind:value={filter}
				options={[
					{ value: 'all', label: 'All' },
					{ value: 'captured', label: 'Captured' },
					{ value: 'building', label: 'Building' },
					{ value: 'designed', label: 'Designed' },
					{ value: 'proposed', label: 'Proposed' },
				]}
			/>
		</div>

		{#if grouped.length > 1}
			<nav class="ov-toc" aria-label="Jump to domain">
				{#each grouped as domain (domain.id)}
					<a href={`#domain-${domain.id}`} class="ov-toc-pill">
						<span class="ov-toc-id">{domain.id}</span>
						<span class="ov-toc-count">{domain.captured}/{domain.stories.length}</span>
					</a>
				{/each}
			</nav>
		{/if}

		{#if grouped.length === 0}
			<p class="ov-empty">No user stories match this filter.</p>
		{:else}
			<div class="ov-sections">
				{#each grouped as domain (domain.id)}
					<section id={`domain-${domain.id}`} class="ov-section">
						<div class="ov-sec-head">
							<span class="ov-sec-id">{domain.id}</span>
							<h2 class="ov-sec-title">{domain.title}</h2>
							<span class="ov-sec-ratio">{domain.captured} of {domain.stories.length} captured</span>
						</div>

						<div class="ov-table-wrap">
							<table class="ov-table">
								<thead>
									<tr>
										<th scope="col" class="col-id">ID</th>
										<th scope="col" class="col-story">User story</th>
										<th scope="col" class="col-route">Route</th>
										<th scope="col" class="col-status">Status</th>
										<th scope="col" class="col-flow">Flow screens</th>
										<th scope="col" class="col-act"><span class="sr-only">Action</span></th>
									</tr>
								</thead>
								<tbody>
									{#each domain.stories as story (story.id)}
										{@const counts = countsByStory.get(story.id)}
										<tr class="ov-row">
											<td class="col-id">
												<button type="button" class="ov-id-link" onclick={() => onopen(story.id)}>
													{story.id}
												</button>
											</td>
											<td class="col-story">
												<button type="button" class="ov-story-link" onclick={() => onopen(story.id)}>
													<span class="ov-story-name">{story.title}</span>
													{#if story.userStory}
														<span class="ov-story-desc">{story.userStory}</span>
													{/if}
												</button>
											</td>
											<td class="col-route">
												<code class="ov-route">{cleanRoutes(story.routes)}</code>
											</td>
											<td class="col-status">
												<Badge tone={badgeTone(story.status)} dot={story.status === 'shipped' || story.status === 'building'}>
													{story.status}
												</Badge>
											</td>
											<td class="col-flow">
												{#if counts && counts.captured > 0}
													<span class="ov-flow-meta">{counts.captured}/{counts.frames} shots · {counts.edges} arrows</span>
												{:else if counts}
													<span class="ov-flow-spec">{counts.frames} spec · {counts.edges} arrows</span>
												{:else}
													<span class="ov-flow-none">Not created</span>
												{/if}
											</td>
											<td class="col-act">
												{#if counts}
													<Button variant="ghost" size="sm" onclick={() => onopen(story.id)}>
														<span>Open</span>
														<Icon icon={ArrowRight} size={13} />
													</Button>
												{:else if canWriteDisk}
													<Button variant="secondary" size="sm" onclick={() => oncreateFlow(story)}>
														<Icon icon={Plus} size={13} />
														<span>Create flow</span>
													</Button>
												{:else}
													<Button variant="ghost" size="sm" onclick={() => onopen(story.id)}>
														<span>Spec</span>
													</Button>
												{/if}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</section>
				{/each}
			</div>
		{/if}
	</div>
</div>

<style>
	.ov-scroll {
		height: 100%;
		overflow-y: auto;
		padding: clamp(24px, 3vw, 48px) clamp(24px, 3vw, 48px) 72px;
	}

	.ov-doc {
		display: flex;
		flex-direction: column;
		gap: 24px;
		width: 100%;
	}

	.ov-header {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-bottom: 20px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ov-eyebrow {
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.08em;
		color: var(--nv-accent-text);
	}

	.ov-title {
		margin: 0;
		font-size: 26px;
		line-height: 1.15;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ov-lede {
		margin: 0;
		max-width: 64ch;
		font-size: 14px;
		line-height: 1.55;
		color: var(--nv-text-2);
	}

	.ov-lede code {
		padding: 1px 6px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		font-family: var(--font-mono, monospace);
		font-size: 12px;
		color: var(--nv-text);
	}

	.ov-stats {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		margin-top: 6px;
		font-family: var(--font-mono, monospace);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ov-stat strong {
		font-weight: 600;
		color: var(--nv-text);
	}

	.ov-stat-accent strong {
		color: var(--nv-accent-text);
	}

	.ov-sep {
		color: var(--nv-border-strong);
	}

	.ov-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.ov-search {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 1 1 260px;
		max-width: 380px;
		height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text-3);
	}

	.ov-search-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
	}

	.ov-search-input::placeholder {
		color: var(--nv-text-3);
	}

	.ov-toc {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.ov-toc-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 28px;
		padding: 0 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		text-decoration: none;
		color: var(--nv-text-2);
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.ov-toc-pill:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.ov-toc-id {
		font-weight: 600;
		color: var(--nv-text);
	}

	.ov-toc-count {
		color: var(--nv-text-3);
	}

	.ov-empty {
		margin: 0;
		padding: 36px 16px;
		text-align: center;
		font-size: 13.5px;
		color: var(--nv-text-3);
		border-radius: var(--nv-r-lg);
		border: 1px dashed var(--nv-border-strong);
	}

	.ov-sections {
		display: flex;
		flex-direction: column;
		gap: 28px;
	}

	.ov-section {
		display: flex;
		flex-direction: column;
		gap: 10px;
		scroll-margin-top: 20px;
	}

	.ov-sec-head {
		display: flex;
		align-items: baseline;
		gap: 10px;
	}

	.ov-sec-id {
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.06em;
		color: var(--nv-accent-text);
	}

	.ov-sec-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ov-sec-ratio {
		margin-inline-start: auto;
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ov-table-wrap {
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.ov-table {
		width: 100%;
		border-collapse: collapse;
		text-align: left;
	}

	.ov-table thead tr {
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ov-table th {
		padding: 9px 14px;
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		font-weight: 600;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.ov-row {
		border-bottom: 1px solid var(--nv-border);
		transition: background var(--nv-dur-fast) ease;
	}

	.ov-row:last-child {
		border-bottom: 0;
	}

	@media (hover: hover) {
		.ov-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ov-table td {
		padding: 12px 14px;
		vertical-align: top;
	}

	.col-id {
		width: 96px;
		white-space: nowrap;
	}

	.col-story {
		min-width: 220px;
	}

	.col-route {
		width: 190px;
	}

	.col-status {
		width: 110px;
		white-space: nowrap;
	}

	.col-flow {
		width: 176px;
		white-space: nowrap;
	}

	.col-act {
		width: 116px;
		text-align: right;
		white-space: nowrap;
	}

	.ov-id-link {
		padding: 0;
		border: 0;
		background: transparent;
		font-family: var(--font-mono, monospace);
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.ov-story-link {
		display: flex;
		flex-direction: column;
		gap: 3px;
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		text-align: left;
		cursor: pointer;
	}

	.ov-story-name {
		font-size: 13.5px;
		font-weight: 600;
		line-height: 1.35;
		color: var(--nv-text);
	}

	.ov-story-desc {
		font-size: 12px;
		line-height: 1.45;
		color: var(--nv-text-3);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.ov-route {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ov-flow-meta {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-accent-text);
	}

	.ov-flow-spec {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ov-flow-none {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	@media (max-width: 900px) {
		.col-route,
		.col-flow {
			display: none;
		}
	}

	@media (max-width: 767px) {
		.ov-scroll {
			padding: 20px 20px 56px;
		}

		.ov-search {
			max-width: none;
			flex-basis: 100%;
		}

		.ov-search-input {
			font-size: 16px;
		}

		.col-id,
		.col-act {
			display: none;
		}

		.col-story {
			min-width: 0;
			width: auto;
		}

		.col-status {
			width: auto;
		}

		.ov-table td,
		.ov-table th {
			padding: 10px 10px;
		}
	}
</style>
