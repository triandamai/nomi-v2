<script lang="ts">
	import { Pencil, Plus, Sparkles, Trash2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectSkillRecord, ProjectSkillsOverview, ProjectSkillTarget } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';

	type Props = {
		data: ProjectSkillsOverview | null;
		loading: boolean;
		failed: boolean;
		busy: boolean;
		canEdit: boolean;
		onretry: () => void;
		oncreate: (input: {
			name: string;
			description: string;
			target_agent: ProjectSkillTarget;
			instructions: string;
		}) => Promise<ProjectSkillRecord | null>;
		onupdate: (
			skillId: string,
			patch: Partial<{
				name: string;
				description: string;
				target_agent: ProjectSkillTarget;
				instructions: string;
				enabled: boolean;
			}>,
		) => Promise<boolean>;
		ondelete: (skillId: string) => Promise<boolean>;
	};

	let { data, loading, failed, busy, canEdit, onretry, oncreate, onupdate, ondelete }: Props = $props();

	let targetFilter = $state<'all' | ProjectSkillTarget>('all');
	let dialogOpen = $state(false);
	let editingId = $state<string | null>(null);
	let draftName = $state('');
	let draftDescription = $state('');
	let draftTarget = $state<ProjectSkillTarget>('all');
	let draftInstructions = $state('');

	const skills = $derived(data?.skills ?? []);
	const filteredSkills = $derived.by(() => {
		if (targetFilter === 'all') return skills;
		return skills.filter((s) => s.target_agent === targetFilter || s.target_agent === 'all');
	});

	const targetOptions = $derived([
		{ value: 'all', label: m.skills_target_all() },
		{ value: 'koda', label: m.skills_target_koda() },
		{ value: 'sora', label: m.skills_target_sora() },
		{ value: 'dana', label: m.skills_target_dana() },
		{ value: 'kala', label: m.skills_target_kala() },
	]);

	const starterTemplates: Array<{
		name: string;
		description: string;
		target_agent: ProjectSkillTarget;
		instructions: string;
	}> = [
		{
			name: 'Accessibility & mobile polish',
			description: 'Verify touch targets, contrast, and zero horizontal overflow on every UI edit.',
			target_agent: 'koda',
			instructions:
				'Check every edited screen at 390px and 1280px widths. Keep buttons at least 40px tall on mobile and never expose raw HTTP error codes.',
		},
		{
			name: 'Plain customer copy',
			description: 'Keep headings, empty states, and labels short and friendly for non-technical users.',
			target_agent: 'all',
			instructions:
				'Write clear everyday copy. Avoid developer jargon, keep error states actionable, and state what to do next.',
		},
		{
			name: 'Visual hierarchy check',
			description: 'Keep spacing on a 4px grid and preserve calm neutral surfaces.',
			target_agent: 'sora',
			instructions:
				'Use semantic surface tokens, avoid heavy shadows, and keep one primary call to action per section.',
		},
	];

	function targetLabel(target: ProjectSkillTarget): string {
		return targetOptions.find((o) => o.value === target)?.label ?? target;
	}

	function openCreate(preset?: (typeof starterTemplates)[number]) {
		editingId = null;
		draftName = preset?.name ?? '';
		draftDescription = preset?.description ?? '';
		draftTarget = preset?.target_agent ?? 'all';
		draftInstructions = preset?.instructions ?? '';
		dialogOpen = true;
	}

	function openEdit(skill: ProjectSkillRecord) {
		editingId = skill.id;
		draftName = skill.name;
		draftDescription = skill.description;
		draftTarget = skill.target_agent;
		draftInstructions = skill.instructions;
		dialogOpen = true;
	}

	async function submitDialog() {
		const name = draftName.trim();
		const instructions = draftInstructions.trim();
		if (!name || !instructions) return;
		if (editingId) {
			const ok = await onupdate(editingId, {
				name,
				description: draftDescription.trim(),
				target_agent: draftTarget,
				instructions,
			});
			if (ok) dialogOpen = false;
		} else {
			const created = await oncreate({
				name,
				description: draftDescription.trim(),
				target_agent: draftTarget,
				instructions,
			});
			if (created) dialogOpen = false;
		}
	}
</script>

<div class="sk-root">
	<div class="sk-head">
		<div class="sk-head-copy">
			<h2 class="sk-title">{m.skills_title()}</h2>
			<p class="sk-sub">{m.skills_subtitle()}</p>
		</div>
		<div class="sk-head-actions">
			<div class="sk-filter">
				<Select
					options={targetOptions}
					value={targetFilter}
					onchange={(v) => (targetFilter = v as ProjectSkillTarget)}
				/>
			</div>
			{#if canEdit}
				<Button variant="primary" size="sm" onclick={() => openCreate()}>
					<Icon icon={Plus} size={14} />
					{m.skills_add()}
				</Button>
			{/if}
		</div>
	</div>

	{#if loading && !data}
		<div class="sk-list">
			<Skeleton shape="card" height="96px" />
			<Skeleton shape="card" height="96px" />
		</div>
	{:else if failed && !data}
		<StateBanner
			kind="error"
			title={m.skills_load_failed()}
			detail={m.files_try_again()}
			actionLabel={m.files_try_again()}
			onAction={onretry}
		/>
	{:else}
		{#if filteredSkills.length === 0}
			<StateBanner
				kind="empty"
				title={m.skills_empty_title()}
				detail={m.skills_empty_detail()}
				actionLabel={canEdit ? m.skills_add() : undefined}
				onAction={canEdit ? () => openCreate() : undefined}
			/>
		{:else}
			<div class="sk-list">
				{#each filteredSkills as skill (skill.id)}
					<article class="sk-card" data-disabled={!skill.enabled}>
						<div class="sk-card-top">
							<div class="sk-card-meta">
								<div class="sk-card-title-row">
									<h3 class="sk-card-name">{skill.name}</h3>
									<Badge tone={skill.enabled ? 'accent' : 'neutral'}>
										{targetLabel(skill.target_agent)}
									</Badge>
								</div>
								{#if skill.description}
									<p class="sk-card-desc">{skill.description}</p>
								{/if}
							</div>
							<div class="sk-card-controls">
								{#if canEdit}
									<Switch
										checked={skill.enabled}
										label={skill.name}
										onchange={(next) => void onupdate(skill.id, { enabled: next })}
									/>
									<Button
										variant="ghost"
										size="sm"
										ariaLabel={m.skills_edit_title()}
										onclick={() => openEdit(skill)}
									>
										<Icon icon={Pencil} size={14} />
									</Button>
									<Button
										variant="ghost"
										size="sm"
										ariaLabel={m.files_remove()}
										onclick={() => void ondelete(skill.id)}
									>
										<Icon icon={Trash2} size={14} />
									</Button>
								{/if}
							</div>
						</div>
						<p class="sk-card-body">{skill.instructions}</p>
					</article>
				{/each}
			</div>
		{/if}

		{#if canEdit}
			<section class="sk-templates">
				<h3 class="sk-templates-title">{m.skills_templates_heading()}</h3>
				<div class="sk-template-grid">
					{#each starterTemplates as tpl (tpl.name)}
						<button type="button" class="sk-tpl-card" onclick={() => openCreate(tpl)}>
							<div class="sk-tpl-head">
								<Icon icon={Sparkles} size={14} />
								<span class="sk-tpl-name">{tpl.name}</span>
							</div>
							<p class="sk-tpl-desc">{tpl.description}</p>
						</button>
					{/each}
				</div>
			</section>
		{/if}
	{/if}
</div>

<Dialog
	open={dialogOpen}
	title={editingId ? m.skills_edit_title() : m.skills_new_title()}
	onclose={() => (dialogOpen = false)}
>
	<div class="sk-dialog-body">
		<Input
			label={m.skills_name_label()}
			placeholder={m.skills_name_placeholder()}
			bind:value={draftName}
		/>
		<Input
			label={m.skills_desc_label()}
			placeholder={m.skills_desc_placeholder()}
			bind:value={draftDescription}
		/>
		<Select
			label={m.skills_target_label()}
			options={targetOptions}
			value={draftTarget}
			onchange={(v) => (draftTarget = v as ProjectSkillTarget)}
		/>
		<Textarea
			label={m.skills_instructions_label()}
			placeholder={m.skills_instructions_placeholder()}
			rows={5}
			bind:value={draftInstructions}
		/>
	</div>
	{#snippet footer()}
		<Button variant="ghost" onclick={() => (dialogOpen = false)}>{m.common_cancel()}</Button>
		<Button
			variant="primary"
			disabled={busy || !draftName.trim() || !draftInstructions.trim()}
			onclick={() => void submitDialog()}
		>
			{m.showcase_save()}
		</Button>
	{/snippet}
</Dialog>

<style>
	.sk-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 20px;
		color: var(--nv-text);
	}

	.sk-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.sk-head-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.sk-title {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sk-sub {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.sk-head-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.sk-filter {
		width: 156px;
	}

	.sk-list {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sk-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.sk-card[data-disabled='true'] {
		opacity: 0.7;
	}

	.sk-card-top {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.sk-card-meta {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
		flex: 1;
	}

	.sk-card-title-row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.sk-card-name {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sk-card-desc {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sk-card-controls {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.sk-card-body {
		margin: 0;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-bg);
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
		line-height: 1.5;
		white-space: pre-wrap;
	}

	.sk-templates {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.sk-templates-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sk-template-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
		gap: 12px;
	}

	.sk-tpl-card {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		font-family: inherit;
		cursor: pointer;
		transition:
			border-color var(--nv-dur-fast) ease,
			background var(--nv-dur-fast) ease;
	}

	.sk-tpl-card:hover {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-hover);
	}

	.sk-tpl-head {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--nv-text);
	}

	.sk-tpl-name {
		font-size: var(--nv-text-sm);
		font-weight: 500;
	}

	.sk-tpl-desc {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
		line-height: 1.45;
	}

	.sk-dialog-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	@container (max-width: 440px) {
		.sk-head-actions {
			width: 100%;
		}

		.sk-filter {
			flex: 1;
			width: auto;
		}
	}
</style>
