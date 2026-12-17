<script lang="ts">
	import {
		Box,
		CheckCircle2,
		Code2,
		Download,
		Eye,
		FileCode2,
		Layers,
		Search,
		Upload,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import { resolveFrameCapturePath, validateNomiFlow, type ParsedFlowScene } from '$lib/flows/document';
	import type { FlowInspectElement, FlowStoryRecord, FlowTheme } from '$lib/flows/types';

	type Props = {
		story: FlowStoryRecord | null;
		scene: ParsedFlowScene | null;
		theme: FlowTheme;
		inspectByCapture: Record<string, FlowInspectElement[]>;
		selectedFrameId: string | null;
		selectedInspect: { frameId: string; elementId: string } | null;
		allLive: boolean;
		onselectFrame: (frameId: string) => void;
		onselectInspect: (frameId: string, element: FlowInspectElement) => void;
		ondownloadFlow: () => void;
		onimportFlow: (rawJson: string) => void;
		ontoggleAllLive: () => void;
	};

	let {
		story,
		scene,
		theme,
		inspectByCapture,
		selectedFrameId,
		selectedInspect,
		allLive,
		onselectFrame,
		onselectInspect,
		ondownloadFlow,
		onimportFlow,
		ontoggleAllLive,
	}: Props = $props();

	let fileInputEl = $state<HTMLInputElement>();
	let filterQuery = $state('');

	const validationErrors = $derived(scene ? validateNomiFlow(JSON.stringify(scene.doc)) : []);

	const activeFrame = $derived.by(() => {
		if (!scene || scene.frames.length === 0) return null;
		const preferredId = selectedInspect?.frameId ?? selectedFrameId;
		if (preferredId) {
			const hit = scene.frames.find((f) => f.id === preferredId);
			if (hit) return hit;
		}
		return scene.frames.find((f) => Boolean(f.captures?.dark || f.captures?.light)) ?? scene.frames[0];
	});

	const frameElements = $derived.by<FlowInspectElement[]>(() => {
		if (!activeFrame) return [];
		const rel = resolveFrameCapturePath(activeFrame, theme);
		if (!rel) return [];
		return inspectByCapture[rel] ?? [];
	});

	const filteredElements = $derived.by(() => {
		const q = filterQuery.trim().toLowerCase();
		if (!q) return frameElements;
		return frameElements.filter((el) =>
			el.label.toLowerCase().includes(q) ||
			(el.component ?? '').toLowerCase().includes(q) ||
			el.tag.toLowerCase().includes(q),
		);
	});

	async function handleFilePick(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		const text = await file.text();
		onimportFlow(text);
		input.value = '';
	}
</script>

<div class="dsb-wrap" data-nv-scroll>
	{#if !story || !scene}
		<p class="dsb-empty">Open any captured user story to inspect UI elements, measure spacing redlines, and copy Nomi v4 tokens.</p>
	{:else}
		<section class="dsb-sec">
			<div class="dsb-head">
				<span class="dsb-kicker">SCREENS ({scene.frames.length})</span>
				<Icon icon={Layers} size={12} />
			</div>

			<div class="dsb-screen-pills">
				{#each scene.frames as frame (frame.id)}
					{@const rel = resolveFrameCapturePath(frame, theme)}
					{@const count = rel ? (inspectByCapture[rel]?.length ?? 0) : 0}
					<button
						type="button"
						class="dsb-screen-btn"
						data-active={activeFrame?.id === frame.id}
						onclick={() => onselectFrame(frame.id)}
					>
						<span class="dsb-node-name">{frame.name}</span>
						<span class="dsb-node-type" data-shot={count > 0}>{count > 0 ? `${count}` : 'spec'}</span>
					</button>
				{/each}
			</div>
		</section>

		<section class="dsb-sec">
			<div class="dsb-head">
				<span class="dsb-kicker">ELEMENTS ({filteredElements.length})</span>
				<Icon icon={Box} size={12} />
			</div>

			{#if frameElements.length > 0}
				<div class="dsb-filter">
					<Icon icon={Search} size={12} />
					<input
						type="search"
						bind:value={filterQuery}
						placeholder="Filter Button, Input, text…"
						aria-label="Filter inspected elements"
						class="dsb-filter-input"
					/>
				</div>

				<div class="dsb-el-list">
					{#each filteredElements as el (el.id)}
						{@const isActive = selectedInspect?.frameId === activeFrame?.id && selectedInspect?.elementId === el.id}
						<button
							type="button"
							class="dsb-el-row"
							data-active={isActive}
							onclick={() => activeFrame && onselectInspect(activeFrame.id, el)}
						>
							<span class="dsb-el-kind" data-ds={Boolean(el.component)}>{el.component ?? el.tag}</span>
							<span class="dsb-el-label">{el.label}</span>
							<span class="dsb-el-dim">{el.w}×{el.h}</span>
						</button>
					{:else}
						<p class="dsb-none">No elements match "{filterQuery}".</p>
					{/each}
				</div>
			{:else}
				<p class="dsb-none">No DOM element map captured for this frame yet. Run <code>npm run flows:snap</code> after building this screen.</p>
			{/if}
		</section>

		<section class="dsb-sec">
			<div class="dsb-head">
				<span class="dsb-kicker">SOURCE & SYNC</span>
				<Badge tone={validationErrors.length === 0 ? 'accent' : 'danger'} dot>
					{validationErrors.length === 0 ? 'Valid' : `${validationErrors.length} issues`}
				</Badge>
			</div>

			<div class="dsb-meta-card">
				<div class="dsb-meta-row">
					<Icon icon={FileCode2} size={13} />
					<code>{story.flowPath ?? `docs/ux/flows/${story.id}-${story.slug}.flow.json`}</code>
				</div>
				{#each story.routeFiles as rf (rf)}
					<div class="dsb-meta-row">
						<Icon icon={Code2} size={13} />
						<code>{rf.replace(/^frontend-new\//, '')}</code>
					</div>
				{/each}
			</div>

			<div class="dsb-actions">
				<Button variant="secondary" size="sm" width="full" onclick={ontoggleAllLive}>
					<Icon icon={Eye} size={13} />
					<span>{allLive ? 'Show screenshots' : 'Compare live routes'}</span>
				</Button>
				<div class="dsb-action-row">
					<Button variant="secondary" size="sm" width="full" onclick={() => fileInputEl?.click()}>
						<Icon icon={Upload} size={13} />
						<span>Import</span>
					</Button>
					<Button variant="secondary" size="sm" width="full" onclick={ondownloadFlow}>
						<Icon icon={Download} size={13} />
						<span>Export</span>
					</Button>
				</div>
				<input
					bind:this={fileInputEl}
					type="file"
					accept=".json,application/json"
					class="dsb-hidden-input"
					onchange={handleFilePick}
				/>
			</div>
		</section>

		{#if story.components.length > 0}
			<section class="dsb-sec">
				<div class="dsb-head">
					<span class="dsb-kicker">$LIB/UI COMPONENTS</span>
					<Icon icon={CheckCircle2} size={12} />
				</div>
				<div class="dsb-comps">
					{#each story.components as comp (comp)}
						<a href="/ds" class="dsb-comp-chip">{comp.replace(/^src\/lib\/ui\//, '')}</a>
					{/each}
				</div>
			</section>
		{/if}
	{/if}
</div>

<style>
	.dsb-wrap {
		flex: 1;
		overflow-y: auto;
		padding: 12px 10px 28px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.dsb-empty,
	.dsb-none {
		margin: 0;
		padding: 6px 4px;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.dsb-none code {
		font-family: var(--font-mono, monospace);
		color: var(--nv-text-2);
	}

	.dsb-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.dsb-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		color: var(--nv-text-3);
	}

	.dsb-kicker {
		font-family: var(--font-mono, monospace);
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.08em;
		color: var(--nv-text-3);
	}

	.dsb-screen-pills,
	.dsb-el-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.dsb-el-list {
		max-height: 280px;
		overflow-y: auto;
	}

	.dsb-screen-btn,
	.dsb-el-row {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
		min-height: 28px;
		padding: 4px 7px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11.5px;
		text-align: left;
		cursor: pointer;
	}

	.dsb-screen-btn[data-active='true'],
	.dsb-el-row[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	@media (hover: hover) {
		.dsb-screen-btn:hover,
		.dsb-el-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.dsb-node-name,
	.dsb-el-label {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.dsb-node-type,
	.dsb-el-dim {
		flex-shrink: 0;
		font-family: var(--font-mono, monospace);
		font-size: 9.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.dsb-node-type[data-shot='true'] {
		color: var(--nv-accent-text);
	}

	.dsb-el-kind {
		flex-shrink: 0;
		padding: 1px 5px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		font-family: var(--font-mono, monospace);
		font-size: 9.5px;
		color: var(--nv-text-2);
	}

	.dsb-el-kind[data-ds='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.dsb-filter {
		display: flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text-3);
	}

	.dsb-filter-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 12px;
	}

	.dsb-filter-input::placeholder {
		color: var(--nv-text-3);
	}

	.dsb-meta-card {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 8px 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.dsb-meta-row {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--nv-text-3);
	}

	.dsb-meta-row code {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		color: var(--nv-text-2);
	}

	.dsb-actions {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.dsb-action-row {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 6px;
	}

	.dsb-hidden-input {
		display: none;
	}

	.dsb-comps {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.dsb-comp-chip {
		padding: 3px 7px;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	@media (hover: hover) {
		.dsb-comp-chip:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-accent-text);
		}
	}
</style>
