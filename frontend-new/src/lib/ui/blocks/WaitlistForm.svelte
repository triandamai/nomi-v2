<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { CircleCheck, Plus, WifiOff, TriangleAlert } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '../primitives/Button.svelte';
	import Input from '../primitives/Input.svelte';
	import Select from '../primitives/Select.svelte';

	export type WaitlistStatus = 'idle' | 'submitting' | 'done' | 'closed' | 'error' | 'offline';

	export type WaitlistFormCopy = {
		emailLabel: string;
		emailPlaceholder: string;
		moreLabel: string;
		typeLabel: string;
		types: { value: string; label: string }[];
		buildingLabel: string;
		buildingPlaceholder: string;
		submit: string;
		submitting: string;
		note: string;
		doneTitle: string;
		doneDetail: string;
		closedTitle: string;
		closedDetail: string;
		errorDetail: string;
		offlineDetail: string;
	};

	type Props = {
		variant?: 'full' | 'inline';
		align?: 'start' | 'center';
		labelHidden?: boolean;
		status?: WaitlistStatus;
		copy: WaitlistFormCopy;
		action?: string;
		email?: string;
		businessType?: string;
		building?: string;
		emailError?: string;
		hidden?: Record<string, string>;
		attach?: Attachment<HTMLFormElement>;
		meta?: Snippet;
		extra?: Snippet;
	};

	let {
		variant = 'full',
		align = 'start',
		labelHidden = false,
		status = 'idle',
		copy,
		action,
		email = $bindable(''),
		businessType = $bindable(''),
		building = $bindable(''),
		emailError,
		hidden = {},
		attach,
		meta,
		extra,
	}: Props = $props();

	const formId = $props.id();
	const emailId = `${formId}-email`;
	const noteId = `${formId}-note`;
	const moreId = `${formId}-more`;
	const busy = $derived(status === 'submitting');
	const told = $derived(businessType !== '' || building !== '');
	let moreOpen = $state(false);

	$effect(() => {
		if (told) moreOpen = true;
	});
</script>

<div class="wf" data-variant={variant} data-align={align} aria-live="polite">
	{#if status === 'done'}
		<div class="wf-panel" data-tone="done" role="status">
			<span class="wf-panel-icon" aria-hidden="true"><Icon icon={CircleCheck} size={18} /></span>
			<div class="wf-panel-copy">
				<span class="wf-panel-title">{copy.doneTitle}</span>
				<span class="wf-panel-detail">{copy.doneDetail}</span>
			</div>
		</div>
	{:else if status === 'closed'}
		<div class="wf-panel" data-tone="closed" role="status">
			<div class="wf-panel-copy">
				<span class="wf-panel-title">{copy.closedTitle}</span>
				<span class="wf-panel-detail">{copy.closedDetail}</span>
			</div>
		</div>
	{:else}
		<form class="wf-form" method="POST" {action} aria-describedby={noteId} aria-busy={busy ? 'true' : undefined} {@attach attach}>
			{#each Object.entries(hidden) as [name, value] (name)}
				<input type="hidden" {name} {value} />
			{/each}
			<label class="wf-label" class:wf-label-hidden={labelHidden} for={emailId}>{copy.emailLabel}</label>
			<div class="wf-row">
				<Input
					id={emailId}
					class="wf-email"
					name="email"
					type="email"
					inputmode="email"
					autocomplete="email"
					placeholder={copy.emailPlaceholder}
					bind:value={email}
					error={emailError}
				/>
				<Button variant="primary" type="submit" disabled={busy} class="wf-submit">
					<span>{busy ? copy.submitting : copy.submit}</span>
				</Button>
			</div>
			<div class="wf-subbar" data-split={variant === 'full' ? '' : undefined}>
				{#if variant === 'full'}
					<button
						type="button"
						class="wf-more-btn"
						aria-expanded={moreOpen}
						aria-controls={moreId}
						data-open={moreOpen ? '' : undefined}
						onclick={() => (moreOpen = !moreOpen)}
					>
						<span class="wf-more-icon" aria-hidden="true"><Icon icon={Plus} size={13} /></span>
						<span>{copy.moreLabel}</span>
					</button>
				{/if}
				<span id={noteId} class="wf-note">
					{#if meta}
						{@render meta()}
					{:else}
						{copy.note}
					{/if}
				</span>
			</div>
			{#if variant === 'full' && moreOpen}
				<div id={moreId} class="wf-fields-card">
					<div class="wf-fields">
						<Select name="business_type" label={copy.typeLabel} options={copy.types} bind:value={businessType} />
						<Input name="building" label={copy.buildingLabel} placeholder={copy.buildingPlaceholder} bind:value={building} />
					</div>
				</div>
			{/if}
			{#if extra}
				{@render extra()}
			{/if}
			{#if status === 'error' || status === 'offline'}
				<div class="wf-alert" data-tone={status} role="alert">
					<Icon icon={status === 'offline' ? WifiOff : TriangleAlert} size={14} />
					<span>{status === 'offline' ? copy.offlineDetail : copy.errorDetail}</span>
				</div>
			{/if}
		</form>
	{/if}
</div>

<style>
	.wf {
		width: 100%;
		container-type: inline-size;
	}

	.wf-form {
		display: flex;
		flex-direction: column;
		gap: 10px;
		text-align: start;
	}

	.wf-label {
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
	}

	.wf-label-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.wf-row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: start;
		gap: 8px;
	}

	.wf-row :global(.wf-email .nv-input) {
		min-height: 48px;
		padding-inline: 14px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		font-size: 15.5px;
	}

	.wf-row :global(.wf-submit) {
		height: 48px;
		padding-inline: 20px;
		border-radius: var(--nv-r-md);
		font-size: 14.5px;
	}

	.wf-subbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 16px;
		margin-top: 2px;
	}

	.wf-subbar[data-split] {
		justify-content: space-between;
	}

	.wf-more-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 32px;
		padding: 0 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font: inherit;
		font-size: 12.5px;
		font-weight: 500;
		line-height: 1;
		cursor: pointer;
		transition:
			background-color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.wf-more-btn:hover {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.wf-more-btn:active {
		transform: scale(0.98);
	}

	.wf-more-btn[data-open] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.wf-more-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.wf-more-btn[data-open] .wf-more-icon {
		color: var(--nv-text);
		transform: rotate(45deg);
	}

	.wf-fields-card {
		padding: 14px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		animation: wf-arrive var(--nv-dur-base) var(--nv-ease-out);
	}

	.wf-fields {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: 12px;
	}

	.wf-note {
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.5;
		text-wrap: pretty;
	}

	.wf[data-align='center'] .wf-subbar {
		justify-content: center;
	}

	.wf[data-align='center'] .wf-note {
		text-align: center;
	}

	.wf-alert {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		font-size: 13px;
		line-height: 1.45;
	}

	.wf-alert[data-tone='error'] {
		background: var(--nv-danger-soft);
		color: var(--nv-text);
	}

	.wf-alert[data-tone='offline'] {
		background: var(--nv-warn-soft);
		color: var(--nv-text);
	}

	.wf-alert :global(svg) {
		flex-shrink: 0;
		margin-top: 2px;
	}

	.wf-panel {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 16px 18px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-align: start;
		animation: wf-arrive var(--nv-dur-base) var(--nv-ease-out);
	}

	.wf-panel[data-tone='done'] {
		border-color: color-mix(in oklab, var(--nv-accent) 35%, transparent);
		background: var(--nv-accent-soft);
	}

	.wf-panel-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
		margin-top: 1px;
	}

	.wf-panel-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
	}

	.wf-panel-title {
		font-size: 15px;
		font-weight: var(--nv-weight-medium, 500);
		text-wrap: balance;
	}

	.wf-panel-detail {
		color: var(--nv-text-2);
		font-size: 13.5px;
		line-height: 1.5;
		text-wrap: pretty;
	}

	@keyframes wf-arrive {
		from {
			opacity: 0;
			transform: translateY(4px) scale(0.99);
		}
	}

	@container (max-width: 440px) {
		.wf-row,
		.wf-fields {
			grid-template-columns: minmax(0, 1fr);
		}

		.wf-row :global(.wf-submit) {
			width: 100%;
		}

		.wf-subbar[data-split] {
			flex-direction: column;
			align-items: flex-start;
			gap: 10px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.wf-panel,
		.wf-fields-card {
			animation: none;
		}

		.wf-more-btn,
		.wf-more-icon {
			transition: none;
		}

		.wf-more-btn:active {
			transform: none;
		}
	}
</style>
