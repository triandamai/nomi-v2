<script lang="ts">
	import {
		Bold,
		Code,
		Globe,
		Italic,
		Link2,
		List,
		Plus,
		Quote,
		Shuffle,
		Trash2,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectShowcase, ProjectShowcaseUpdateInput } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type ShowcasePanelProps = {
		showcase: ProjectShowcase | null;
		fallbackName?: string;
		loading?: boolean;
		failed?: boolean;
		saving?: boolean;
		uploading?: boolean;
		onRetry?: () => void;
		onSave?: (input: ProjectShowcaseUpdateInput) => Promise<boolean> | boolean;
		onUploadScreenshot?: (file: File) => void;
		onRemoveScreenshot?: (shotId: string) => void;
		class?: string;
	};

	const CATEGORIES = [
		'Business',
		'Commerce',
		'Productivity',
		'Food & Beverage',
		'Community',
		'Portfolio',
		'Other',
	];

	let {
		showcase,
		fallbackName = '',
		loading = false,
		failed = false,
		saving = false,
		uploading = false,
		onRetry,
		onSave,
		onUploadScreenshot,
		onRemoveScreenshot,
		class: className = '',
	}: ShowcasePanelProps = $props();

	let isPublic = $state(false);
	let isRemixable = $state(false);
	let name = $state('');
	let subtitle = $state('');
	let category = $state('Other');
	let description = $state('');
	let editorMode = $state<'rich' | 'markdown' | 'preview'>('rich');
	let fileInput = $state<HTMLInputElement>();
	let lastSyncedKey = '';
	const descriptionId = $props.id();

	$effect(() => {
		if (!showcase) return;
		const key = `${showcase.showcase}:${showcase.remixable}:${showcase.name}:${showcase.subtitle}:${showcase.category}:${showcase.description}`;
		if (key === lastSyncedKey) return;
		lastSyncedKey = key;
		isPublic = showcase.showcase;
		isRemixable = Boolean(showcase.remixable);
		name = showcase.name || fallbackName;
		subtitle = showcase.subtitle ?? showcase.blurb ?? '';
		category = showcase.category || 'Other';
		description = showcase.description ?? '';
	});

	const canEdit = $derived(showcase?.can_edit ?? true);
	const screenshots = $derived(showcase?.screenshots ?? []);

	const payload = (overrides: Partial<ProjectShowcaseUpdateInput> = {}): ProjectShowcaseUpdateInput => ({
		showcase: overrides.showcase ?? isPublic,
		remixable: overrides.remixable ?? isRemixable,
		name: name.trim() || fallbackName,
		subtitle: subtitle.trim() || null,
		blurb: subtitle.trim() || null,
		category,
		description: description.trim() || null,
		...overrides,
	});

	const togglePublic = (next: boolean) => {
		isPublic = next;
		void onSave?.(payload({ showcase: next }));
	};

	const toggleRemixable = (next: boolean) => {
		isRemixable = next;
		void onSave?.(payload({ remixable: next }));
	};

	const handleSave = () => {
		void onSave?.(payload());
	};

	const wrapSelection = (before: string, after = before) => {
		description = description ? `${description}${before}text${after}` : `${before}text${after}`;
	};

	const handleUpload = (event: Event) => {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (file) onUploadScreenshot?.(file);
	};
</script>

<div class="sc-root {className}">
	<input
		bind:this={fileInput}
		type="file"
		accept="image/png,image/jpeg,image/webp,image/gif"
		class="sc-hidden"
		onchange={handleUpload}
	/>

	{#if loading && !showcase}
		<div class="sc-skeleton">
			<Skeleton shape="line" width="100%" height="68px" />
			<Skeleton shape="line" width="100%" height="68px" />
			<Skeleton shape="card" height="240px" />
		</div>
	{:else if failed && !showcase}
		<StateBanner
			kind="error"
			title={m.showcase_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.action_retry()}
			onAction={onRetry}
		/>
	{:else}
		<section class="sc-toggle-card">
			<div class="sc-toggle-lead">
				<span class="sc-toggle-icon">
					<Icon icon={Globe} size={18} />
				</span>
				<div class="sc-toggle-copy">
					<span class="sc-toggle-title">{m.showcase_public_visibility()}</span>
					<span class="sc-toggle-hint">
						{m.showcase_public_visibility_hint()}
						{#if showcase?.profile_url}
							<span class="sc-profile-link">{showcase.profile_url}</span>
						{/if}
					</span>
				</div>
			</div>
			<Switch
				checked={isPublic}
				disabled={!canEdit || saving}
				label={m.showcase_public_visibility()}
				onchange={togglePublic}
			/>
		</section>

		<section class="sc-toggle-card">
			<div class="sc-toggle-lead">
				<span class="sc-toggle-icon">
					<Icon icon={Shuffle} size={18} />
				</span>
				<div class="sc-toggle-copy">
					<span class="sc-toggle-title">{m.showcase_remixable()}</span>
					<span class="sc-toggle-hint">{m.showcase_remixable_hint()}</span>
				</div>
			</div>
			<Switch
				checked={isRemixable}
				disabled={!canEdit || saving}
				label={m.showcase_remixable()}
				onchange={toggleRemixable}
			/>
		</section>

		<section class="sc-card">
			<div class="sc-fields">
				<Input
					label={m.showcase_name_label()}
					bind:value={name}
					disabled={!canEdit}
				/>
				<Input
					label={m.showcase_subtitle_label()}
					placeholder={m.showcase_subtitle_placeholder()}
					bind:value={subtitle}
					disabled={!canEdit}
				/>
				<div class="sc-cat-wrap">
					<Select
						label={m.showcase_category_label()}
						bind:value={category}
						disabled={!canEdit}
						options={CATEGORIES.map((c) => ({ value: c, label: c }))}
					/>
				</div>

				<div class="sc-editor">
					<label class="sc-field-label" for={descriptionId}>{m.showcase_description_label()}</label>
					<div class="sc-editor-box" data-mono={editorMode === 'markdown' ? 'true' : undefined}>
						<div class="sc-editor-bar">
							<div class="sc-format-btns">
								<button type="button" class="sc-fmt-btn" aria-label="Bold" onclick={() => wrapSelection('**')}>
									<Icon icon={Bold} size={14} />
								</button>
								<button type="button" class="sc-fmt-btn" aria-label="Italic" onclick={() => wrapSelection('_')}>
									<Icon icon={Italic} size={14} />
								</button>
								<button type="button" class="sc-fmt-btn" aria-label="Code" onclick={() => wrapSelection('`')}>
									<Icon icon={Code} size={14} />
								</button>
								<button type="button" class="sc-fmt-btn" aria-label="List" onclick={() => wrapSelection('\n- ', '')}>
									<Icon icon={List} size={14} />
								</button>
								<button type="button" class="sc-fmt-btn" aria-label="Quote" onclick={() => wrapSelection('\n> ', '')}>
									<Icon icon={Quote} size={14} />
								</button>
								<button type="button" class="sc-fmt-btn" aria-label="Link" onclick={() => wrapSelection('[', '](https://)')}>
									<Icon icon={Link2} size={14} />
								</button>
							</div>
							<Segmented
								ariaLabel="Editor mode"
								bind:value={editorMode}
								options={[
									{ value: 'rich', label: m.showcase_mode_rich() },
									{ value: 'markdown', label: m.showcase_mode_markdown() },
									{ value: 'preview', label: m.showcase_mode_preview() },
								]}
							/>
						</div>
						{#if editorMode === 'preview'}
							<div class="sc-preview-pane">
								{#if description.trim()}
									<p class="sc-preview-text">{description}</p>
								{:else}
									<p class="sc-preview-empty">{m.showcase_description_placeholder()}</p>
								{/if}
							</div>
						{:else}
							<Textarea
								id={descriptionId}
								rows={5}
								placeholder={m.showcase_description_placeholder()}
								bind:value={description}
								disabled={!canEdit}
							/>
						{/if}
					</div>
				</div>
			</div>

			{#if canEdit}
				<div class="sc-card-footer">
					<Button variant="primary" size="sm" loading={saving} onclick={handleSave}>
						{saving ? m.showcase_saving() : m.showcase_save()}
					</Button>
				</div>
			{/if}
		</section>

		<section class="sc-card">
			<div class="sc-shots-head">
				<h3 class="sc-shots-title">{m.showcase_screenshots_heading()}</h3>
				<p class="sc-shots-hint">{m.showcase_screenshots_hint()}</p>
			</div>
			<div class="sc-shots-grid">
				{#each screenshots as shot (shot.id)}
					<div class="sc-shot-tile">
						<img class="sc-shot-img" src={shot.url} alt={shot.alt || name || 'Screenshot'} />
						{#if canEdit}
							<button
								type="button"
								class="sc-shot-remove"
								aria-label="Remove screenshot"
								onclick={() => onRemoveScreenshot?.(shot.id)}
							>
								<Icon icon={Trash2} size={14} />
							</button>
						{/if}
					</div>
				{/each}
				{#if canEdit && screenshots.length < 6}
					<button
						type="button"
						class="sc-shot-add"
						disabled={uploading}
						aria-label="Upload screenshot"
						onclick={() => fileInput?.click()}
					>
						<Icon icon={Plus} size={20} />
					</button>
				{/if}
			</div>
		</section>
	{/if}
</div>

<style>
	.sc-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		width: 100%;
		max-width: 960px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.sc-hidden {
		display: none;
	}

	.sc-skeleton {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sc-toggle-card {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.sc-toggle-lead {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		min-width: 0;
	}

	.sc-toggle-icon {
		color: var(--nv-text-2);
		margin-top: 2px;
		flex-shrink: 0;
	}

	.sc-toggle-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.sc-toggle-title {
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sc-toggle-hint {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sc-profile-link {
		margin-left: 4px;
		color: var(--nv-text);
		text-decoration: underline;
	}

	.sc-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow: hidden;
	}

	.sc-fields {
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.sc-cat-wrap {
		max-width: 240px;
	}

	.sc-editor {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.sc-field-label {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sc-editor-box {
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-bg);
		overflow: hidden;
		transition:
			border-color var(--nv-dur-fast) ease,
			box-shadow var(--nv-dur-fast) ease;
	}

	.sc-editor-box:focus-within {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.sc-editor-box :global(.nv-ta-field) {
		gap: 0;
	}

	.sc-editor-box :global(.nv-ta) {
		border: 0;
		border-radius: 0;
		background: transparent;
		box-shadow: none;
		padding: 12px;
		display: block;
	}

	.sc-editor-box :global(.nv-ta:focus-visible) {
		border: 0;
		outline: none;
		box-shadow: none;
	}

	.sc-editor-box[data-mono='true'] :global(.nv-ta) {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
	}

	.sc-editor-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		background: var(--nv-surface-2);
		border-block-end: 1px solid var(--nv-border);
		flex-wrap: wrap;
	}

	.sc-format-btns {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.sc-fmt-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border: none;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.sc-fmt-btn:hover {
			background: var(--nv-surface);
			color: var(--nv-text);
		}
	}

	.sc-preview-pane {
		padding: 16px;
		min-height: 112px;
	}

	.sc-preview-text {
		margin: 0;
		font-size: var(--nv-text-md);
		color: var(--nv-text);
		white-space: pre-wrap;
	}

	.sc-preview-empty {
		margin: 0;
		font-size: var(--nv-text-md);
		color: var(--nv-text-2);
	}

	.sc-card-footer {
		display: flex;
		justify-content: flex-end;
		padding: 12px 16px;
		background: var(--nv-surface-2);
		border-top: 1px solid var(--nv-border);
	}

	.sc-shots-head {
		padding: 16px 16px 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.sc-shots-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sc-shots-hint {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sc-shots-grid {
		padding: 16px;
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.sc-shot-tile {
		position: relative;
		aspect-ratio: 16 / 10;
		border-radius: var(--nv-r-md);
		overflow: hidden;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.sc-shot-img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.sc-shot-remove {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 28px;
		height: 28px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		display: grid;
		place-items: center;
		cursor: pointer;
	}

	.sc-shot-add {
		aspect-ratio: 16 / 10;
		border-radius: var(--nv-r-md);
		border: 1px dashed var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text-2);
		display: grid;
		place-items: center;
		cursor: pointer;
		transition: background 140ms var(--nv-ease-out), color 140ms var(--nv-ease-out);
	}

	@media (hover: hover) and (pointer: fine) {
		.sc-shot-add:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	@container (max-width: 560px) {
		.sc-shots-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sc-cat-wrap {
			max-width: none;
		}
	}
</style>
