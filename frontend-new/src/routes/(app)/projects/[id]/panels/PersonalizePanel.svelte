<script lang="ts">
	import { Save } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { PersonalizeScope, ProjectPersonalizeOverview } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type EditorMode = 'rich' | 'markdown' | 'preview';

	type Props = {
		data: ProjectPersonalizeOverview | null;
		loading: boolean;
		failed: boolean;
		savingScope: PersonalizeScope | null;
		canEdit: boolean;
		onretry: () => void;
		onsave: (scope: PersonalizeScope, content: string) => Promise<boolean>;
	};

	let { data, loading, failed, savingScope, canEdit, onretry, onsave }: Props = $props();

	let personalText = $state('');
	let orgText = $state('');
	let appText = $state('');
	let personalMode = $state<EditorMode>('rich');
	let orgMode = $state<EditorMode>('rich');
	let appMode = $state<EditorMode>('rich');
	let hydrated = $state(false);

	$effect(() => {
		if (data && !hydrated) {
			personalText = data.personal.content;
			orgText = data.organization.content;
			appText = data.app.content;
			hydrated = true;
		}
	});

	const maxChars = $derived(data?.max_chars ?? 10000);
	const modeOptions = $derived([
		{ value: 'rich', label: m.showcase_mode_rich() },
		{ value: 'markdown', label: m.showcase_mode_markdown() },
		{ value: 'preview', label: m.showcase_mode_preview() },
	]);

	function appendSnippet(scope: PersonalizeScope, snippet: string) {
		if (!canEdit) return;
		if (scope === 'personal') personalText = personalText ? `${personalText}\n${snippet}` : snippet;
		if (scope === 'organization') orgText = orgText ? `${orgText}\n${snippet}` : snippet;
		if (scope === 'app') appText = appText ? `${appText}\n${snippet}` : snippet;
	}

	function renderLines(raw: string): string[] {
		return raw
			.split(/\r?\n/)
			.map((line) => line.trim())
			.filter(Boolean);
	}
</script>

<div class="pz-root">
	<div class="pz-head">
		<h2 class="pz-title">{m.personalize_title()}</h2>
		<p class="pz-sub">{m.personalize_subtitle()}</p>
	</div>

	{#if loading && !data}
		<div class="pz-stack">
			<Skeleton shape="card" height="180px" />
			<Skeleton shape="card" height="180px" />
			<Skeleton shape="card" height="180px" />
		</div>
	{:else if failed && !data}
		<StateBanner
			kind="error"
			title={m.personalize_load_failed()}
			detail={m.files_try_again()}
			actionLabel={m.files_try_again()}
			onAction={onretry}
		/>
	{:else}
		{@const cards = [
			{
				scope: 'personal' as PersonalizeScope,
				title: m.personalize_personal_title(),
				hint: m.personalize_personal_hint(),
				value: personalText,
				saved: data?.personal.content ?? '',
				mode: personalMode,
				setMode: (v: EditorMode) => (personalMode = v),
				setValue: (v: string) => (personalText = v),
			},
			{
				scope: 'organization' as PersonalizeScope,
				title: m.personalize_org_title(),
				hint: m.personalize_org_hint(),
				value: orgText,
				saved: data?.organization.content ?? '',
				mode: orgMode,
				setMode: (v: EditorMode) => (orgMode = v),
				setValue: (v: string) => (orgText = v),
			},
			{
				scope: 'app' as PersonalizeScope,
				title: m.personalize_app_title(),
				hint: m.personalize_app_hint(),
				value: appText,
				saved: data?.app.content ?? '',
				mode: appMode,
				setMode: (v: EditorMode) => (appMode = v),
				setValue: (v: string) => (appText = v),
			},
		]}

		<div class="pz-stack">
			{#each cards as card (card.scope)}
				{@const dirty = card.value !== card.saved}
				{@const saving = savingScope === card.scope}
				<section class="pz-card">
					<div class="pz-card-head">
						<div class="pz-card-title-row">
							<h3 class="pz-card-title">{card.title}</h3>
							{#if data?.plan_name && data.plan_slug !== 'free'}
								<Badge tone="neutral">{data.plan_name}</Badge>
							{/if}
						</div>
						<p class="pz-card-hint">{card.hint}</p>
					</div>

					<div class="pz-editor-shell">
						<div class="pz-toolbar">
							<div class="pz-fmt-group">
								<button
									type="button"
									class="pz-fmt-btn"
									disabled={!canEdit}
									onclick={() => appendSnippet(card.scope, '## Heading')}
								>
									H2
								</button>
								<button
									type="button"
									class="pz-fmt-btn"
									disabled={!canEdit}
									onclick={() => appendSnippet(card.scope, '- Rule item')}
								>
									List
								</button>
								<button
									type="button"
									class="pz-fmt-btn"
									disabled={!canEdit}
									onclick={() => appendSnippet(card.scope, '`code`')}
								>
									Code
								</button>
							</div>
							<Segmented
								ariaLabel={`${card.title} mode`}
								options={modeOptions}
								value={card.mode}
								onchange={(v: string) => card.setMode(v as EditorMode)}
							/>
						</div>

						{#if card.mode === 'preview'}
							<div class="pz-preview">
								{#if renderLines(card.value).length === 0}
									<p class="pz-empty-preview">{m.personalize_placeholder()}</p>
								{:else}
									{#each renderLines(card.value) as line, i (i)}
										<p class="pz-preview-line">{line}</p>
									{/each}
								{/if}
							</div>
						{:else}
							<textarea
								class="pz-textarea"
								data-mono={card.mode === 'markdown'}
								aria-label={card.title}
								placeholder={m.personalize_placeholder()}
								maxlength={maxChars}
								disabled={!canEdit}
								value={card.value}
								oninput={(e) => card.setValue(e.currentTarget.value)}
							></textarea>
						{/if}

						<div class="pz-counter">
							<span>{card.value.length}/{maxChars}</span>
						</div>
					</div>

					<div class="pz-card-foot">
						<Button
							variant="primary"
							size="sm"
							disabled={!canEdit || saving || !dirty}
							onclick={() => void onsave(card.scope, card.value)}
						>
							<Icon icon={Save} size={14} />
							{saving ? m.personalize_saving() : m.personalize_save()}
						</Button>
					</div>
				</section>
			{/each}
		</div>
	{/if}
</div>

<style>
	.pz-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		color: var(--nv-text);
	}

	.pz-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.pz-title {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.pz-sub {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.pz-stack {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.pz-card {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.pz-card-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.pz-card-title-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.pz-card-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.pz-card-hint {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.pz-editor-shell {
		display: flex;
		flex-direction: column;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.pz-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		flex-wrap: wrap;
	}

	.pz-fmt-group {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.pz-fmt-btn {
		height: 28px;
		padding: 0 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-family: inherit;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.pz-fmt-btn:hover:not(:disabled) {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.pz-textarea {
		width: 100%;
		min-height: 120px;
		padding: 12px;
		border: 0;
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-family: var(--nv-font-sans);
		line-height: 1.5;
		resize: vertical;
	}

	.pz-textarea[data-mono='true'] {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-sm);
	}

	.pz-textarea:focus-visible {
		outline: none;
	}

	.pz-preview {
		min-height: 120px;
		padding: 12px;
		background: var(--nv-surface);
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.pz-preview-line {
		margin: 0;
		font-size: var(--nv-text-md);
		color: var(--nv-text);
		line-height: 1.5;
	}

	.pz-empty-preview {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.pz-counter {
		display: flex;
		justify-content: flex-end;
		padding: 4px 12px;
		border-top: 1px solid var(--nv-border);
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pz-card-foot {
		display: flex;
		justify-content: flex-end;
	}

	@container (max-width: 440px) {
		.pz-card-foot :global(button) {
			width: 100%;
		}
	}
</style>
