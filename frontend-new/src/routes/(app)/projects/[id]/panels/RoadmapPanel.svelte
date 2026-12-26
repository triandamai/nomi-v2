<script lang="ts">
	import { Check, Circle, Clock, Plus, Search, Sparkles, Trash2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type {
		ProjectRoadmapOverview,
		RoadmapInitiative,
		RoadmapInitiativeStatus,
		RoadmapMilestone,
		RoadmapMilestoneStatus,
	} from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';

	type Props = {
		data: ProjectRoadmapOverview | null;
		loading: boolean;
		failed: boolean;
		busy: boolean;
		canEdit: boolean;
		onretry: () => void;
		oncreateinitiative: (input: {
			title: string;
			status?: RoadmapInitiativeStatus;
			product_notes?: string;
			engineering_notes?: string;
		}) => Promise<RoadmapInitiative | null>;
		onupdateinitiative: (
			initId: string,
			patch: Partial<{
				title: string;
				status: RoadmapInitiativeStatus;
				product_notes: string;
				engineering_notes: string;
			}>,
		) => Promise<boolean>;
		ondeleteinitiative: (initId: string) => Promise<boolean>;
		oncreatemilestone: (initId: string, title: string) => Promise<RoadmapMilestone | null>;
		onupdatemilestone: (
			msId: string,
			patch: Partial<{ title: string; status: RoadmapMilestoneStatus }>,
		) => Promise<boolean>;
		ondeletemilestone: (msId: string) => Promise<boolean>;
		onaskkoda: (initiative: RoadmapInitiative, milestone: RoadmapMilestone) => void;
	};

	let {
		data,
		loading,
		failed,
		busy,
		canEdit,
		onretry,
		oncreateinitiative,
		onupdateinitiative,
		ondeleteinitiative,
		oncreatemilestone,
		onupdatemilestone,
		ondeletemilestone,
		onaskkoda,
	}: Props = $props();

	let selectedId = $state<string | null>(null);
	let searchQuery = $state('');
	let milestoneFilter = $state<'all' | RoadmapMilestoneStatus>('all');
	let createOpen = $state(false);
	let draftTitle = $state('');
	let draftStatus = $state<RoadmapInitiativeStatus>('draft');
	let draftProductNotes = $state('');
	let draftEngineeringNotes = $state('');
	let addingMilestone = $state(false);
	let newMilestoneTitle = $state('');
	let editProductNotes = $state('');
	let editEngineeringNotes = $state('');
	let lastSyncedInitId = $state<string | null>(null);

	const initiatives = $derived(data?.initiatives ?? []);
	const filteredInitiatives = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		if (!q) return initiatives;
		return initiatives.filter((item) => item.title.toLowerCase().includes(q));
	});

	const activeInitiative = $derived(
		initiatives.find((item) => item.id === selectedId) ?? filteredInitiatives[0] ?? initiatives[0] ?? null,
	);

	const visibleMilestones = $derived.by(() => {
		if (!activeInitiative) return [];
		if (milestoneFilter === 'all') return activeInitiative.milestones;
		return activeInitiative.milestones.filter((ms) => ms.status === milestoneFilter);
	});

	$effect(() => {
		if (activeInitiative && activeInitiative.id !== lastSyncedInitId) {
			lastSyncedInitId = activeInitiative.id;
			editProductNotes = activeInitiative.product_notes;
			editEngineeringNotes = activeInitiative.engineering_notes;
			addingMilestone = false;
			newMilestoneTitle = '';
		}
	});

	const initiativeStatusOptions = $derived([
		{ value: 'draft', label: m.roadmap_status_draft() },
		{ value: 'in_progress', label: m.roadmap_status_in_progress() },
		{ value: 'completed', label: m.roadmap_status_completed() },
		{ value: 'archived', label: m.roadmap_status_archived() },
	]);

	const milestoneStatusOptions = $derived([
		{ value: 'not_started', label: m.roadmap_ms_not_started() },
		{ value: 'in_progress', label: m.roadmap_ms_in_progress() },
		{ value: 'completed', label: m.roadmap_ms_completed() },
	]);

	const milestoneFilterOptions = $derived([
		{ value: 'all', label: m.roadmap_filter_all() },
		{ value: 'not_started', label: m.roadmap_ms_not_started() },
		{ value: 'in_progress', label: m.roadmap_ms_in_progress() },
		{ value: 'completed', label: m.roadmap_ms_completed() },
	]);

	function nextMilestoneStatus(current: RoadmapMilestoneStatus): RoadmapMilestoneStatus {
		if (current === 'not_started') return 'in_progress';
		if (current === 'in_progress') return 'completed';
		return 'not_started';
	}

	function openCreateDialog() {
		draftTitle = '';
		draftStatus = 'draft';
		draftProductNotes = '';
		draftEngineeringNotes = '';
		createOpen = true;
	}

	async function submitInitiative() {
		const title = draftTitle.trim();
		if (!title) return;
		const created = await oncreateinitiative({
			title,
			status: draftStatus,
			product_notes: draftProductNotes,
			engineering_notes: draftEngineeringNotes,
		});
		createOpen = false;
		if (created) {
			selectedId = created.id;
		}
	}

	async function submitMilestone() {
		if (!activeInitiative) return;
		const title = newMilestoneTitle.trim();
		if (!title) return;
		await oncreatemilestone(activeInitiative.id, title);
		newMilestoneTitle = '';
		addingMilestone = false;
	}

	async function saveNotes() {
		if (!activeInitiative || !canEdit) return;
		if (
			editProductNotes === activeInitiative.product_notes &&
			editEngineeringNotes === activeInitiative.engineering_notes
		) {
			return;
		}
		await onupdateinitiative(activeInitiative.id, {
			product_notes: editProductNotes,
			engineering_notes: editEngineeringNotes,
		});
	}
</script>

<div class="rm-root">
	{#if loading && !data}
		<div class="rm-loading">
			<Skeleton shape="line" width="180px" height="20px" />
			<Skeleton shape="card" height="140px" />
			<Skeleton shape="card" height="180px" />
		</div>
	{:else if failed && !data}
		<StateBanner
			kind="error"
			title={m.roadmap_load_failed()}
			detail={m.files_try_again()}
			actionLabel={m.files_try_again()}
			onAction={onretry}
		/>
	{:else}
		<div class="rm-split">
			<aside class="rm-list-pane" aria-label={m.roadmap_initiatives()}>
				<div class="rm-list-head">
					<span class="rm-list-title">{m.roadmap_initiatives()}</span>
					{#if canEdit}
						<Button
							variant="ghost"
							size="sm"
							ariaLabel={m.roadmap_new_initiative()}
							onclick={openCreateDialog}
						>
							<Icon icon={Plus} size={14} />
						</Button>
					{/if}
				</div>

				<div class="rm-search-wrap">
					<span class="rm-search-ico" aria-hidden="true">
						<Icon icon={Search} size={14} />
					</span>
					<input
						class="rm-search-input"
						type="search"
						placeholder={m.roadmap_search_placeholder()}
						aria-label={m.roadmap_search_placeholder()}
						bind:value={searchQuery}
					/>
				</div>

				{#if filteredInitiatives.length === 0}
					<div class="rm-list-empty">
						<p class="rm-muted">{m.roadmap_empty_title()}</p>
					</div>
				{:else}
					<div class="rm-init-list" role="listbox" aria-label={m.roadmap_initiatives()}>
						{#each filteredInitiatives as item (item.id)}
							{@const pct = item.total_count > 0 ? Math.round((item.completed_count / item.total_count) * 100) : 0}
							<button
								type="button"
								class="rm-init-row"
								data-active={activeInitiative?.id === item.id}
								onclick={() => (selectedId = item.id)}
							>
								<span
									class="rm-progress-dot"
									data-done={item.total_count > 0 && item.completed_count === item.total_count}
									style={`--rm-pct: ${pct}%`}
									aria-hidden="true"
								></span>
								<span class="rm-init-name">{item.title}</span>
								<span class="rm-init-ratio">{item.completed_count}/{item.total_count}</span>
							</button>
						{/each}
					</div>
				{/if}
			</aside>

			<section class="rm-detail-pane">
				{#if !activeInitiative}
					<StateBanner
						kind="empty"
						title={m.roadmap_empty_title()}
						detail={m.roadmap_empty_detail()}
						actionLabel={canEdit ? m.roadmap_new_initiative() : undefined}
						onAction={canEdit ? openCreateDialog : undefined}
					/>
				{:else}
					<div class="rm-detail-head">
						<h2 class="rm-detail-title">{activeInitiative.title}</h2>
						<div class="rm-detail-actions">
							{#if canEdit}
								<div class="rm-status-select">
									<Select
										options={initiativeStatusOptions}
										value={activeInitiative.status}
										onchange={(next) =>
											void onupdateinitiative(activeInitiative.id, {
												status: next as RoadmapInitiativeStatus,
											})}
									/>
								</div>
								<Button
									variant="ghost"
									size="sm"
									ariaLabel={m.files_remove()}
									onclick={() => void ondeleteinitiative(activeInitiative.id)}
								>
									<Icon icon={Trash2} size={14} />
								</Button>
							{/if}
						</div>
					</div>

					<div class="rm-section">
						<div class="rm-section-bar">
							<h3 class="rm-section-title">{m.roadmap_milestones()}</h3>
							<div class="rm-section-controls">
								<div class="rm-filter-select">
									<Select
										options={milestoneFilterOptions}
										value={milestoneFilter}
										onchange={(v) => (milestoneFilter = v as 'all' | RoadmapMilestoneStatus)}
									/>
								</div>
								{#if canEdit}
									<Button variant="primary" size="sm" onclick={() => (addingMilestone = true)}>
										<Icon icon={Plus} size={14} />
										{m.roadmap_add_milestone()}
									</Button>
								{/if}
							</div>
						</div>

						{#if addingMilestone}
							<form
								class="rm-inline-form"
								onsubmit={(e) => {
									e.preventDefault();
									void submitMilestone();
								}}
							>
								<div class="rm-inline-input">
									<Input
										placeholder={m.roadmap_milestone_placeholder()}
										bind:value={newMilestoneTitle}
									/>
								</div>
								<Button type="submit" variant="primary" size="sm">{m.showcase_save()}</Button>
								<Button variant="ghost" size="sm" onclick={() => (addingMilestone = false)}>
									{m.common_cancel()}
								</Button>
							</form>
						{/if}

						<div class="rm-ms-table">
							<div class="rm-ms-cols">
								<span>{m.roadmap_name_col()}</span>
								<span>{m.roadmap_status_col()}</span>
							</div>
							{#if visibleMilestones.length === 0}
								<p class="rm-muted rm-ms-empty">{m.roadmap_milestone_placeholder()}</p>
							{:else}
								{#each visibleMilestones as ms (ms.id)}
									<div class="rm-ms-row">
										<div class="rm-ms-main">
											<button
												type="button"
												class="rm-ms-check"
												data-status={ms.status}
												disabled={!canEdit}
												aria-label={ms.title}
												onclick={() =>
													void onupdatemilestone(ms.id, {
														status: nextMilestoneStatus(ms.status),
													})}
											>
												{#if ms.status === 'completed'}
													<Icon icon={Check} size={12} />
												{:else if ms.status === 'in_progress'}
													<Icon icon={Clock} size={12} />
												{:else}
													<Icon icon={Circle} size={12} />
												{/if}
											</button>
											<span class="rm-ms-title" data-done={ms.status === 'completed'}>{ms.title}</span>
										</div>

										<div class="rm-ms-end">
											{#if canEdit}
												<Button
													variant="ghost"
													size="sm"
													onclick={() => onaskkoda(activeInitiative, ms)}
												>
													<Icon icon={Sparkles} size={13} />
													{m.roadmap_ask_koda()}
												</Button>
												<div class="rm-ms-status-pick">
													<Select
														options={milestoneStatusOptions}
														value={ms.status}
														onchange={(val) =>
															void onupdatemilestone(ms.id, {
																status: val as RoadmapMilestoneStatus,
															})}
													/>
												</div>
												<Button
													variant="ghost"
													size="sm"
													ariaLabel={m.files_remove()}
													onclick={() => void ondeletemilestone(ms.id)}
												>
													<Icon icon={Trash2} size={13} />
												</Button>
											{:else}
												<span class="rm-muted">
													{milestoneStatusOptions.find((o) => o.value === ms.status)?.label ?? ms.status}
												</span>
											{/if}
										</div>
									</div>
								{/each}
							{/if}
						</div>
					</div>

					<div class="rm-section">
						<h3 class="rm-section-title">{m.roadmap_product_notes()}</h3>
						<textarea
							class="rm-notes-ta"
							aria-label={m.roadmap_product_notes()}
							placeholder={m.roadmap_notes_placeholder()}
							rows={4}
							disabled={!canEdit}
							bind:value={editProductNotes}
							onblur={() => void saveNotes()}
						></textarea>
					</div>

					<div class="rm-section">
						<h3 class="rm-section-title">{m.roadmap_engineering_notes()}</h3>
						<textarea
							class="rm-notes-ta"
							aria-label={m.roadmap_engineering_notes()}
							placeholder={m.roadmap_notes_placeholder()}
							rows={4}
							disabled={!canEdit}
							bind:value={editEngineeringNotes}
							onblur={() => void saveNotes()}
						></textarea>
					</div>
				{/if}
			</section>
		</div>
	{/if}
</div>

<Dialog open={createOpen} title={m.roadmap_new_initiative()} onclose={() => (createOpen = false)}>
	<div class="rm-dialog-body">
		<Input
			label={m.roadmap_initiative_title()}
			placeholder={m.roadmap_initiative_title()}
			bind:value={draftTitle}
		/>
		<Select
			label={m.roadmap_status_col()}
			options={initiativeStatusOptions}
			value={draftStatus}
			onchange={(v) => (draftStatus = v as RoadmapInitiativeStatus)}
		/>
		<Textarea
			label={m.roadmap_product_notes()}
			placeholder={m.roadmap_notes_placeholder()}
			rows={3}
			bind:value={draftProductNotes}
		/>
		<Textarea
			label={m.roadmap_engineering_notes()}
			placeholder={m.roadmap_notes_placeholder()}
			rows={3}
			bind:value={draftEngineeringNotes}
		/>
	</div>
	{#snippet footer()}
		<Button variant="ghost" onclick={() => (createOpen = false)}>{m.common_cancel()}</Button>
		<Button
			variant="primary"
			disabled={busy || !draftTitle.trim()}
			onclick={() => void submitInitiative()}
		>
			{m.roadmap_create_initiative()}
		</Button>
	{/snippet}
</Dialog>

<style>
	.rm-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		color: var(--nv-text);
	}

	.rm-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.rm-split {
		display: grid;
		grid-template-columns: 240px minmax(0, 1fr);
		gap: 0;
		flex: 1;
		min-height: 0;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.rm-list-pane {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-bg);
		min-width: 0;
	}

	.rm-list-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.rm-list-title {
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.rm-search-wrap {
		position: relative;
		display: flex;
		align-items: center;
	}

	.rm-search-ico {
		position: absolute;
		inset-inline-start: 10px;
		color: var(--nv-text-3);
		pointer-events: none;
		display: inline-flex;
	}

	.rm-search-input {
		width: 100%;
		height: 32px;
		padding: 0 12px 0 32px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-sm);
		font-family: inherit;
	}

	.rm-search-input:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	.rm-init-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
	}

	.rm-init-row {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		min-height: 36px;
		padding: 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-family: inherit;
		text-align: start;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.rm-init-row:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.rm-init-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		font-weight: 500;
	}

	.rm-progress-dot {
		width: 14px;
		height: 14px;
		border-radius: var(--nv-r-pill);
		flex-shrink: 0;
		background: conic-gradient(var(--nv-accent) var(--rm-pct, 0%), var(--nv-border-strong) 0);
	}

	.rm-progress-dot[data-done='true'] {
		background: var(--nv-accent);
	}

	.rm-init-name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.rm-init-ratio {
		flex-shrink: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.rm-detail-pane {
		display: flex;
		flex-direction: column;
		gap: 20px;
		padding: 20px;
		overflow-y: auto;
		min-width: 0;
	}

	.rm-detail-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.rm-detail-title {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.rm-detail-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.rm-status-select {
		width: 144px;
	}

	.rm-section {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.rm-section-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.rm-section-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.rm-section-controls {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.rm-filter-select {
		width: 132px;
	}

	.rm-inline-form {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.rm-inline-input {
		flex: 1;
		min-width: 180px;
	}

	.rm-ms-table {
		display: flex;
		flex-direction: column;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		overflow: hidden;
	}

	.rm-ms-cols {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 12px;
		background: var(--nv-bg);
		border-bottom: 1px solid var(--nv-border);
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.rm-ms-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px;
		border-bottom: 1px solid var(--nv-border);
		flex-wrap: wrap;
	}

	.rm-ms-row:last-child {
		border-bottom: 0;
	}

	.rm-ms-main {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		flex: 1;
	}

	.rm-ms-check {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		cursor: pointer;
		flex-shrink: 0;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.rm-ms-check[data-status='completed'] {
		background: var(--nv-accent);
		border-color: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.rm-ms-check[data-status='in_progress'] {
		border-color: var(--nv-accent);
		color: var(--nv-accent);
	}

	.rm-ms-title {
		font-size: var(--nv-text-md);
		color: var(--nv-text);
		min-width: 0;
		word-break: break-word;
	}

	.rm-ms-title[data-done='true'] {
		color: var(--nv-text-2);
	}

	.rm-ms-end {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.rm-ms-status-pick {
		width: 132px;
	}

	.rm-ms-empty {
		padding: 16px 12px;
		margin: 0;
	}

	.rm-muted {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.rm-list-empty {
		padding: 12px 4px;
	}

	.rm-dialog-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.rm-notes-ta {
		width: 100%;
		padding: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-family: var(--nv-font-sans);
		line-height: 1.5;
		resize: vertical;
	}

	.rm-notes-ta:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	@container (max-width: 680px) {
		.rm-split {
			grid-template-columns: 1fr;
		}

		.rm-list-pane {
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
		}

		.rm-detail-pane {
			padding: 16px;
		}
	}

	@container (max-width: 440px) {
		.rm-ms-end {
			width: 100%;
			justify-content: flex-end;
		}

		.rm-section-controls {
			width: 100%;
			justify-content: space-between;
		}

		.rm-filter-select {
			flex: 1;
			width: auto;
		}
	}
</style>
