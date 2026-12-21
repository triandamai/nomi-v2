<script lang="ts">
	import { ArrowRight, Camera, Layers, List, Plus, Search } from '@lucide/svelte';
	import { CREW, type CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import { parseNomiFlow, resolveFrameCapturePath, routeToLivePath } from '$lib/flows/document';
	import {
		CREW_HANDOFF_CHAIN,
		JOURNEY_STAGES,
		authSurfaceBadge,
		crewDisplayName,
		getStoryAuthSurface,
		matchesAuthFilter,
		resolveStoryCrew,
	} from '$lib/flows/journey';
	import type { FlowDomainMeta, FlowFrame, FlowStoryRecord, FlowTheme, StoryStatus } from '$lib/flows/types';

	type Props = {
		stories: FlowStoryRecord[];
		domains: FlowDomainMeta[];
		theme?: FlowTheme;
		canWriteDisk: boolean;
		loadStoryImages?: (storyId: string) => Promise<Record<string, string>>;
		onopen: (storyId: string, frameId?: string) => void;
		oncreateFlow: (story: FlowStoryRecord) => void;
	};

	let {
		stories,
		domains,
		theme = 'dark',
		canWriteDisk,
		loadStoryImages,
		onopen,
		oncreateFlow,
	}: Props = $props();

	let viewMode = $state<'journey' | 'table'>('journey');
	let authFilter = $state<'all' | 'public' | 'signed-in'>('all');
	let statusFilter = $state<'all' | 'captured' | 'shipped' | 'designed' | 'proposed'>('all');
	let crewFilter = $state<'all' | CrewId>('all');
	let query = $state('');
	let thumbImagesByStory = $state<Record<string, Record<string, string>>>({});
	const requestedStories = new Set<string>();

	const parsedByStory = $derived.by(() => {
		const map = new Map<
			string,
			{
				frames: FlowFrame[];
				captured: number;
				edges: number;
				crew: CrewId[];
				primaryFrame: FlowFrame | null;
			}
		>();
		for (const s of stories) {
			if (!s.flowJson) {
				map.set(s.id, {
					frames: [],
					captured: 0,
					edges: 0,
					crew: resolveStoryCrew(s, []),
					primaryFrame: null,
				});
				continue;
			}
			const parsed = parseNomiFlow(s.flowJson);
			const primaryFrame =
				parsed.frames.find((f) => Boolean(f.captures?.dark || f.captures?.light)) ?? parsed.frames[0] ?? null;
			map.set(s.id, {
				frames: parsed.frames,
				captured: parsed.capturedCount,
				edges: parsed.edges.length,
				crew: resolveStoryCrew(s, parsed.frames),
				primaryFrame,
			});
		}
		return map;
	});

	const summary = $derived.by(() => {
		let withFlow = 0;
		let totalCaptured = 0;
		let totalFrames = 0;
		let totalEdges = 0;
		let publicCount = 0;
		let signedInCount = 0;
		for (const s of stories) {
			const surface = getStoryAuthSurface(s);
			if (surface === 'public' || surface === 'both') publicCount += 1;
			if (surface === 'signed-in' || surface === 'both') signedInCount += 1;
			const meta = parsedByStory.get(s.id);
			if (meta && meta.frames.length > 0) {
				withFlow += 1;
				totalCaptured += meta.captured;
				totalFrames += meta.frames.length;
				totalEdges += meta.edges;
			}
		}
		return { total: stories.length, withFlow, totalCaptured, totalFrames, totalEdges, publicCount, signedInCount };
	});

	const visibleStories = $derived.by(() => {
		const q = query.trim().toLowerCase();
		return stories.filter((s) => {
			const meta = parsedByStory.get(s.id);
			const surface = getStoryAuthSurface(s);
			if (!matchesAuthFilter(surface, authFilter)) return false;
			if (statusFilter === 'captured' && (meta?.captured ?? 0) === 0) return false;
			if (statusFilter === 'shipped' && s.status !== 'shipped' && s.status !== 'building') return false;
			if (statusFilter === 'designed' && s.status !== 'designed') return false;
			if (statusFilter === 'proposed' && s.status !== 'proposed') return false;
			if (crewFilter !== 'all' && !(meta?.crew ?? []).includes(crewFilter)) return false;
			if (!q) return true;
			const crewNames = (meta?.crew ?? []).map((id) => crewDisplayName(id).toLowerCase());
			return (
				s.id.toLowerCase().includes(q) ||
				s.title.toLowerCase().includes(q) ||
				s.userStory.toLowerCase().includes(q) ||
				s.routes.some((r) => r.toLowerCase().includes(q)) ||
				crewNames.some((n) => n.includes(q))
			);
		});
	});

	const visibleStages = $derived.by(() => {
		const byId = new Map(visibleStories.map((s) => [s.id, s]));
		const assigned = new Set<string>();
		const stages = JOURNEY_STAGES.map((stage) => {
			const list: FlowStoryRecord[] = [];
			for (const id of stage.storyIds) {
				const found = byId.get(id);
				if (found) {
					list.push(found);
					assigned.add(id);
				}
			}
			if (stage.fallbackDomains) {
				for (const s of visibleStories) {
					if (!assigned.has(s.id) && stage.fallbackDomains.includes(s.domain)) {
						list.push(s);
						assigned.add(s.id);
					}
				}
			}
			const capturedStories = list.filter((s) => (parsedByStory.get(s.id)?.captured ?? 0) > 0).length;
			const shotCount = list.reduce((sum, s) => sum + (parsedByStory.get(s.id)?.captured ?? 0), 0);
			return {
				...stage,
				stories: list,
				capturedStories,
				shotCount,
			};
		}).filter((stage) => stage.stories.length > 0);

		const leftovers = visibleStories.filter((s) => !assigned.has(s.id));
		if (leftovers.length > 0) {
			stages.push({
				id: 'stage-extra',
				step: 'ADDITIONAL',
				title: 'Additional User Stories',
				subtitle: 'Newly scaffolded stories synced from docs/ux/flows/.',
				authLabel: 'Mixed',
				crew: ['nomi'],
				storyIds: leftovers.map((s) => s.id),
				stories: leftovers,
				capturedStories: leftovers.filter((s) => (parsedByStory.get(s.id)?.captured ?? 0) > 0).length,
				shotCount: leftovers.reduce((sum, s) => sum + (parsedByStory.get(s.id)?.captured ?? 0), 0),
			});
		}
		return stages;
	});

	const groupedByDomain = $derived.by(() => {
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
				const captured = list.filter((s) => (parsedByStory.get(s.id)?.captured ?? 0) > 0).length;
				return {
					id,
					title: domains.find((d) => d.id === id)?.title ?? id,
					stories: list,
					captured,
				};
			});
	});

	function requestStoryThumbnail(storyId: string) {
		if (!loadStoryImages || requestedStories.has(storyId) || thumbImagesByStory[storyId]) return;
		requestedStories.add(storyId);
		void loadStoryImages(storyId)
			.then((images) => {
				thumbImagesByStory = { ...thumbImagesByStory, [storyId]: images };
			})
			.catch(() => {
				requestedStories.delete(storyId);
			});
	}

	function lazyThumb(node: HTMLElement, storyId: string) {
		if (typeof IntersectionObserver === 'undefined') {
			requestStoryThumbnail(storyId);
			return {};
		}
		const obs = new IntersectionObserver(
			(entries) => {
				for (const entry of entries) {
					if (entry.isIntersecting) {
						requestStoryThumbnail(storyId);
						obs.disconnect();
						break;
					}
				}
			},
			{ rootMargin: '280px 0px' },
		);
		obs.observe(node);
		return {
			destroy() {
				obs.disconnect();
			},
		};
	}

	function storyThumbSrc(storyId: string, primaryFrame: FlowFrame | null): string | null {
		if (!primaryFrame) return null;
		const rel = resolveFrameCapturePath(primaryFrame, theme);
		if (!rel) return null;
		return thumbImagesByStory[storyId]?.[rel] ?? null;
	}

	function shortFrameLabel(frame: FlowFrame, index: number): string {
		const cleaned = frame.name
			.replace(/^[A-Z]+-\d{2}\s*\/\s*/i, '')
			.replace(/\s*\([^)]*\)\s*$/g, '')
			.trim();
		if (cleaned.length <= 24) return cleaned;
		if (frame.viewport === 'mobile') return `${index + 1} · Mobile`;
		if (frame.state !== 'populated') return `${index + 1} · ${frame.state}`;
		return cleaned.slice(0, 22) + '…';
	}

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
			<div class="ov-head-top">
				<div class="ov-head-copy">
					<span class="ov-eyebrow">NOMI V4 · FEATURE FLOW BOOK</span>
					<h1 class="ov-title">End-to-end product &amp; crew flow map</h1>
					<p class="ov-lede">
						Complete logged-out and signed-in journey from <code>/welcome</code> and <code>/first-run</code> through crew planning, visual design, full-stack build, live deploy, rollback, and repository/data export.
					</p>
				</div>

				<div class="ov-view-switch">
					<Segmented
						size="sm"
						ariaLabel="Overview display mode"
						bind:value={viewMode}
						options={[
							{ value: 'journey', label: 'Journey Map' },
							{ value: 'table', label: 'Story Index' },
						]}
					/>
				</div>
			</div>

			<div class="ov-stats" aria-label="Flow coverage">
				<span class="ov-stat"><strong>{summary.total}</strong> stories</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat ov-stat-accent"><strong>{summary.totalCaptured}</strong> live Dark &amp; Light screens</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat"><strong>{summary.totalEdges}</strong> flow transitions</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat"><strong>{summary.publicCount}</strong> logged-out</span>
				<span class="ov-sep" aria-hidden="true">·</span>
				<span class="ov-stat"><strong>{summary.signedInCount}</strong> signed-in</span>
			</div>
		</header>

		{#if viewMode === 'journey'}
			<section class="ov-handoff" aria-label="End-to-end crew handoff pipeline">
				<div class="ov-handoff-head">
					<span class="ov-handoff-kicker">ONBOARDING → BUILD → DEPLOY → EXPORT · CREW HANDOFF PIPELINE</span>
					<span class="ov-handoff-sub">Click any stage node to inspect its live screen canvas</span>
				</div>
				<div class="ov-handoff-track">
					{#each CREW_HANDOFF_CHAIN as node (node.id)}
						<button
							type="button"
							class="ov-ho-card"
							onclick={() => onopen(node.targetStoryId)}
						>
							<div class="ov-ho-top">
								<span class="ov-ho-step">{node.step}</span>
								<div class="ov-ho-mascots">
									{#each node.crew as cid (cid)}
										<span class="ov-ho-mascot" title={crewDisplayName(cid)}>
											<Mascot agent={cid} size={16} live={false} />
										</span>
									{/each}
								</div>
								<span class="ov-ho-story">{node.targetStoryId}</span>
							</div>
							<span class="ov-ho-label">{node.label}</span>
							<span class="ov-ho-detail">{node.detail}</span>
						</button>
					{/each}
				</div>
			</section>
		{/if}

		<div class="ov-filters">
			<div class="ov-toolbar">
				<div class="ov-search" data-nv-search-field>
					<Icon icon={Search} size={14} />
					<input
						type="search"
						bind:value={query}
						placeholder="Filter by story ID, title, route, or crew…"
						aria-label="Filter user stories"
						class="ov-search-input"
					/>
				</div>

				<div class="ov-seg-group">
					<Segmented
						size="sm"
						ariaLabel="Filter by authentication state"
						bind:value={authFilter}
						options={[
							{ value: 'all', label: 'All surfaces' },
							{ value: 'public', label: 'Logged out' },
							{ value: 'signed-in', label: 'Signed in' },
						]}
					/>

					<Segmented
						size="sm"
						ariaLabel="Filter stories by status"
						bind:value={statusFilter}
						options={[
							{ value: 'all', label: 'All status' },
							{ value: 'captured', label: 'Captured' },
							{ value: 'shipped', label: 'Shipped' },
							{ value: 'designed', label: 'Designed' },
							{ value: 'proposed', label: 'Proposed' },
						]}
					/>
				</div>
			</div>

			<div class="ov-crew-strip" role="group" aria-label="Filter by acting crew member">
				<button
					type="button"
					class="ov-crew-pill"
					data-active={crewFilter === 'all'}
					onclick={() => (crewFilter = 'all')}
				>
					<span>All crew</span>
				</button>
				{#each CREW as member (member.id)}
					<button
						type="button"
						class="ov-crew-pill"
						data-active={crewFilter === member.id}
						onclick={() => (crewFilter = crewFilter === member.id ? 'all' : member.id)}
					>
						<Mascot agent={member.id} size={16} live={false} />
						<span>{member.name}</span>
					</button>
				{/each}
			</div>
		</div>

		{#if visibleStories.length === 0}
			<div class="ov-empty">
				<p>No user stories match these filters.</p>
				<Button
					variant="secondary"
					size="sm"
					onclick={() => {
						query = '';
						authFilter = 'all';
						statusFilter = 'all';
						crewFilter = 'all';
					}}
				>
					<span>Reset filters</span>
				</Button>
			</div>
		{:else if viewMode === 'journey'}
			{#if visibleStages.length > 1}
				<nav class="ov-toc" aria-label="Jump to product stage">
					{#each visibleStages as stage (stage.id)}
						<a href={`#${stage.id}`} class="ov-toc-pill">
							<span class="ov-toc-id">{stage.step}</span>
							<span class="ov-toc-name">{stage.title.split(',')[0]}</span>
							<span class="ov-toc-count">{stage.stories.length}</span>
						</a>
					{/each}
				</nav>
			{/if}

			<div class="ov-stage-list">
				{#each visibleStages as stage (stage.id)}
					<section id={stage.id} class="ov-stage">
						<div class="ov-stage-head">
							<div class="ov-stage-title-wrap">
								<div class="ov-stage-kicker-row">
									<span class="ov-stage-step">{stage.step}</span>
									<Badge tone={stage.authLabel.startsWith('Logged out') && !stage.authLabel.includes('Signed in') ? 'neutral' : stage.authLabel.includes('→') ? 'violet' : 'accent'}>
										{stage.authLabel}
									</Badge>
									<div class="ov-stage-crew">
										{#each stage.crew as cid (cid)}
											<span class="ov-stage-crew-chip" title={crewDisplayName(cid)}>
												<Mascot agent={cid} size={16} live={false} />
												<span>{crewDisplayName(cid)}</span>
											</span>
										{/each}
									</div>
								</div>
								<h2 class="ov-stage-title">{stage.title}</h2>
								<p class="ov-stage-sub">{stage.subtitle}</p>
							</div>
							<span class="ov-sec-ratio">{stage.shotCount} screens · {stage.capturedStories}/{stage.stories.length} stories</span>
						</div>

						<div class="ov-card-grid">
							{#each stage.stories as story (story.id)}
								{@const meta = parsedByStory.get(story.id)}
								{@const surface = authSurfaceBadge(getStoryAuthSurface(story))}
								{@const thumbSrc = storyThumbSrc(story.id, meta?.primaryFrame ?? null)}
								<article class="ov-card" use:lazyThumb={story.id}>
									<button
										type="button"
										class="ov-thumb-btn"
										aria-label={`Open ${story.id} ${story.title} flow canvas`}
										onclick={() => onopen(story.id)}
									>
										{#if thumbSrc}
											<img src={thumbSrc} alt={`${story.id} ${story.title}`} loading="lazy" class="ov-thumb-img" />
										{:else}
											<div class="ov-thumb-placeholder">
												<Icon icon={Camera} size={18} />
												<span>{meta && meta.captured > 0 ? 'Loading screen…' : `${story.id} preview`}</span>
											</div>
										{/if}
										<div class="ov-thumb-badges">
											<span class="ov-surface-pill" data-tone={surface.tone}>{surface.label}</span>
											{#if meta && meta.frames.length > 0}
												<span class="ov-shot-pill">{meta.captured}/{meta.frames.length} screens · {meta.edges} arrows</span>
											{/if}
										</div>
									</button>

									<div class="ov-card-body">
										<div class="ov-card-meta">
											<button type="button" class="ov-card-id" onclick={() => onopen(story.id)}>{story.id}</button>
											<Badge tone={badgeTone(story.status)} dot={story.status === 'shipped' || story.status === 'building'}>
												{story.status}
											</Badge>
											<code class="ov-card-route">{cleanRoutes(story.routes)}</code>
										</div>

										<button type="button" class="ov-card-title-btn" onclick={() => onopen(story.id)}>
											<span class="ov-card-title">{story.title}</span>
											{#if story.userStory}
												<span class="ov-card-desc">{story.userStory}</span>
											{/if}
										</button>

										<div class="ov-card-crew-row">
											{#if meta && meta.crew.length > 0}
												{#each meta.crew.slice(0, 5) as cid (cid)}
													<span class="ov-mini-crew">
														<Mascot agent={cid} size={16} live={false} />
														<span>{crewDisplayName(cid)}</span>
													</span>
												{/each}
												{#if meta.crew.length > 5}
													<span class="ov-mini-det">+{meta.crew.length - 5} crew</span>
												{/if}
											{:else}
												<span class="ov-mini-det">Deterministic · No LLM turn</span>
											{/if}
										</div>

										{#if meta && meta.frames.length > 0}
											<div class="ov-frame-chips" aria-label={`${story.id} screens`}>
												{#each meta.frames.slice(0, 4) as frame, idx (frame.id)}
													<button
														type="button"
														class="ov-frame-chip"
														data-state={frame.state}
														title={`Jump to ${frame.name}`}
														onclick={() => onopen(story.id, frame.id)}
													>
														<span>{shortFrameLabel(frame, idx)}</span>
													</button>
												{/each}
												{#if meta.frames.length > 4}
													<button type="button" class="ov-frame-chip" onclick={() => onopen(story.id)}>
														<span>+{meta.frames.length - 4}</span>
													</button>
												{/if}
											</div>
										{:else if canWriteDisk}
											<div class="ov-card-foot">
												<Button variant="secondary" size="sm" onclick={() => oncreateFlow(story)}>
													<Icon icon={Plus} size={13} />
													<span>Create flow</span>
												</Button>
											</div>
										{/if}
									</div>
								</article>
							{/each}
						</div>
					</section>
				{/each}
			</div>
		{:else}
			{#if groupedByDomain.length > 1}
				<nav class="ov-toc" aria-label="Jump to domain">
					{#each groupedByDomain as domain (domain.id)}
						<a href={`#domain-${domain.id}`} class="ov-toc-pill">
							<span class="ov-toc-id">{domain.id}</span>
							<span class="ov-toc-count">{domain.captured}/{domain.stories.length}</span>
						</a>
					{/each}
				</nav>
			{/if}

			<div class="ov-sections">
				{#each groupedByDomain as domain (domain.id)}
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
										<th scope="col" class="col-crew">Crew &amp; surface</th>
										<th scope="col" class="col-route">Route</th>
										<th scope="col" class="col-status">Status</th>
										<th scope="col" class="col-flow">Flow screens</th>
										<th scope="col" class="col-act"><span class="sr-only">Action</span></th>
									</tr>
								</thead>
								<tbody>
									{#each domain.stories as story (story.id)}
										{@const meta = parsedByStory.get(story.id)}
										{@const surface = authSurfaceBadge(getStoryAuthSurface(story))}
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
											<td class="col-crew">
												<div class="ov-tbl-crew">
													<Badge tone={surface.tone}>{surface.label}</Badge>
													{#if meta && meta.crew.length > 0}
														<div class="ov-tbl-mascots">
															{#each meta.crew.slice(0, 4) as cid (cid)}
																<span title={crewDisplayName(cid)}>
																	<Mascot agent={cid} size={16} live={false} />
																</span>
															{/each}
														</div>
													{/if}
												</div>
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
												{#if meta && meta.captured > 0}
													<span class="ov-flow-meta">{meta.captured}/{meta.frames.length} shots · {meta.edges} arrows</span>
												{:else if meta && meta.frames.length > 0}
													<span class="ov-flow-spec">{meta.frames.length} spec · {meta.edges} arrows</span>
												{:else}
													<span class="ov-flow-none">Not created</span>
												{/if}
											</td>
											<td class="col-act">
												{#if meta && meta.frames.length > 0}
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
		overflow-x: hidden;
		padding: clamp(20px, 3vw, 40px) clamp(16px, 3vw, 44px) 72px;
	}

	.ov-doc {
		display: flex;
		flex-direction: column;
		gap: 22px;
		width: 100%;
		min-width: 0;
	}

	.ov-header {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding-bottom: 18px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ov-head-top {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 14px;
	}

	.ov-head-copy {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
		flex: 1 1 320px;
	}

	.ov-view-switch {
		flex-shrink: 0;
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
		font-size: clamp(21px, 2.5vw, 26px);
		line-height: 1.18;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ov-lede {
		margin: 0;
		max-width: 68ch;
		font-size: 13.5px;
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

	.ov-handoff {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-rail);
	}

	.ov-handoff-head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 6px;
	}

	.ov-handoff-kicker {
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		font-weight: 600;
		letter-spacing: 0.07em;
		color: var(--nv-accent-text);
	}

	.ov-handoff-sub {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.ov-handoff-track {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 190px), 1fr));
		gap: 8px;
	}

	.ov-ho-card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 5px;
		padding: 10px 11px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.ov-ho-card:hover {
			border-color: var(--nv-accent);
			background: var(--nv-surface-hover);
		}
	}

	.ov-ho-top {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
	}

	.ov-ho-step {
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		font-weight: 600;
		color: var(--nv-accent-text);
	}

	.ov-ho-mascots {
		display: inline-flex;
		align-items: center;
		gap: 3px;
	}

	.ov-ho-mascot {
		display: inline-flex;
	}

	.ov-ho-story {
		margin-inline-start: auto;
		font-family: var(--font-mono, monospace);
		font-size: 10px;
		color: var(--nv-text-3);
	}

	.ov-ho-label {
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ov-ho-detail {
		font-size: 11.5px;
		line-height: 1.4;
		color: var(--nv-text-2);
	}

	.ov-filters {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ov-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ov-seg-group {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		max-width: 100%;
	}

	.ov-search {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 1 1 240px;
		max-width: 360px;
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
		height: 100%;
		min-height: 34px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
	}

	.ov-search-input::placeholder {
		color: var(--nv-text-3);
	}

	.ov-crew-strip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.ov-crew-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.ov-crew-pill:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ov-crew-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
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
		min-height: 28px;
		padding: 2px 10px;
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
		color: var(--nv-accent-text);
	}

	.ov-toc-name {
		font-family: var(--font-sans, sans-serif);
		color: var(--nv-text);
	}

	.ov-toc-count {
		color: var(--nv-text-3);
	}

	.ov-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding: 36px 16px;
		text-align: center;
		font-size: 13.5px;
		color: var(--nv-text-2);
		border-radius: var(--nv-r-lg);
		border: 1px dashed var(--nv-border-strong);
	}

	.ov-empty p {
		margin: 0;
	}

	.ov-stage-list {
		display: flex;
		flex-direction: column;
		gap: 34px;
	}

	.ov-stage {
		display: flex;
		flex-direction: column;
		gap: 14px;
		scroll-margin-top: 20px;
	}

	.ov-stage-head {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: 10px;
		padding-bottom: 10px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ov-stage-title-wrap {
		display: flex;
		flex-direction: column;
		gap: 5px;
		min-width: 0;
		flex: 1 1 280px;
	}

	.ov-stage-kicker-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.ov-stage-step {
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.08em;
		color: var(--nv-accent-text);
	}

	.ov-stage-crew {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 5px;
	}

	.ov-stage-crew-chip {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 7px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 11px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ov-stage-title {
		margin: 0;
		font-size: 17px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.ov-stage-sub {
		margin: 0;
		max-width: 78ch;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ov-card-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
		gap: 14px;
	}

	.ov-card {
		display: flex;
		flex-direction: column;
		min-width: 0;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		overflow: hidden;
		box-shadow: var(--nv-shadow-card);
		transition: border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.ov-card:hover {
			border-color: var(--nv-accent);
		}
	}

	.ov-thumb-btn {
		position: relative;
		display: block;
		width: 100%;
		aspect-ratio: 16 / 10;
		padding: 0;
		border: 0;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
		overflow: hidden;
		cursor: pointer;
	}

	.ov-thumb-img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top left;
		display: block;
	}

	.ov-thumb-placeholder {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
		height: 100%;
		color: var(--nv-text-3);
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
	}

	.ov-thumb-badges {
		position: absolute;
		left: 8px;
		right: 8px;
		bottom: 8px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		pointer-events: none;
	}

	.ov-surface-pill,
	.ov-shot-pill {
		padding: 2px 8px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		font-family: var(--font-mono, monospace);
		font-size: 10px;
		font-weight: 600;
		box-shadow: var(--nv-shadow-card);
	}

	.ov-surface-pill[data-tone='accent'] {
		border-color: var(--nv-accent);
		color: var(--nv-accent-text);
	}

	.ov-surface-pill[data-tone='violet'] {
		border-color: var(--nv-violet);
		color: var(--nv-violet);
	}

	.ov-card-body {
		display: flex;
		flex-direction: column;
		gap: 9px;
		padding: 12px 13px 13px;
		min-width: 0;
		flex: 1;
	}

	.ov-card-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 7px;
		min-width: 0;
	}

	.ov-card-id {
		padding: 0;
		border: 0;
		background: transparent;
		font-family: var(--font-mono, monospace);
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-accent-text);
		cursor: pointer;
	}

	.ov-card-route {
		margin-inline-start: auto;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.ov-card-title-btn {
		display: flex;
		flex-direction: column;
		gap: 4px;
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		text-align: left;
		cursor: pointer;
	}

	.ov-card-title {
		font-size: 14px;
		font-weight: 600;
		line-height: 1.35;
		color: var(--nv-text);
	}

	.ov-card-desc {
		font-size: 12px;
		line-height: 1.45;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.ov-card-crew-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 5px;
	}

	.ov-mini-crew {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		font-size: 11px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.ov-mini-det {
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		color: var(--nv-text-3);
	}

	.ov-frame-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 5px;
		margin-top: auto;
		padding-top: 4px;
	}

	.ov-frame-chip {
		display: inline-flex;
		align-items: center;
		min-height: 26px;
		max-width: 100%;
		padding: 2px 8px;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		color: var(--nv-text-2);
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.ov-frame-chip span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ov-frame-chip[data-state='error'] {
		border-color: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	@media (hover: hover) {
		.ov-frame-chip:hover {
			border-color: var(--nv-accent);
			background: var(--nv-accent-soft);
			color: var(--nv-accent-text);
		}
	}

	.ov-card-foot {
		margin-top: auto;
		padding-top: 4px;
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
		flex-wrap: wrap;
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
		min-width: 210px;
	}

	.col-crew {
		width: 170px;
	}

	.col-route {
		width: 175px;
	}

	.col-status {
		width: 106px;
		white-space: nowrap;
	}

	.col-flow {
		width: 168px;
		white-space: nowrap;
	}

	.col-act {
		width: 110px;
		text-align: right;
		white-space: nowrap;
	}

	.ov-tbl-crew {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 6px;
	}

	.ov-tbl-mascots {
		display: inline-flex;
		align-items: center;
		gap: 4px;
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

	@media (max-width: 1040px) {
		.col-route,
		.col-flow {
			display: none;
		}
	}

	@media (max-width: 767px) {
		.ov-scroll {
			padding: 16px 14px 56px;
		}

		.ov-search {
			max-width: none;
			flex-basis: 100%;
			min-height: 44px;
		}

		.ov-search-input {
			min-height: 42px;
			font-size: 16px;
		}

		.ov-crew-strip {
			flex-wrap: nowrap;
			overflow-x: auto;
			padding-bottom: 4px;
		}

		.ov-crew-pill {
			flex-shrink: 0;
			min-height: 36px;
		}

		.ov-toc-name {
			display: none;
		}

		.col-id,
		.col-crew,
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
