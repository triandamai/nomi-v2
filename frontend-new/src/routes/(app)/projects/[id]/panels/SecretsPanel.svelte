<script lang="ts">
	import { KeyRound, Plus, Trash2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { ago } from '$lib/adapters/time';
	import type { ProjectSecrets } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { sanitizeUiError } from './plainError';

	export type SecretsPanelProps = {
		secrets: ProjectSecrets | null;
		envName?: string;
		envValue?: string;
		envError?: { field?: string; message: string } | null;
		saving?: boolean;
		loading?: boolean;
		loadError?: string | null;
		onNameChange?: (value: string) => void;
		onValueChange?: (value: string) => void;
		onSave?: () => void | Promise<boolean>;
		onRemove?: (name: string) => void;
		onRetry?: () => void;
		class?: string;
	};

	const ENV_KEY_PATTERN = /^[A-Z][A-Z0-9_]*$/;

	let {
		secrets,
		envName = $bindable(''),
		envValue = $bindable(''),
		envError = null,
		saving = false,
		loading = false,
		loadError = null,
		onNameChange,
		onValueChange,
		onSave,
		onRemove,
		onRetry,
		class: className = '',
	}: SecretsPanelProps = $props();

	let clientError = $state<{ field: 'name' | 'value'; message: string } | null>(null);
	let formEl = $state<HTMLFormElement>();

	const activeNameError = $derived(
		clientError?.field === 'name'
			? clientError.message
			: envError?.field === 'name'
				? sanitizeUiError(envError.message, m.env_name_rule())
				: undefined,
	);

	const activeValueError = $derived(
		clientError?.field === 'value'
			? clientError.message
			: envError && envError.field !== 'name'
				? sanitizeUiError(envError.message, m.action_failed())
				: undefined,
	);

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		const normalized = envName.trim().toUpperCase();
		if (!ENV_KEY_PATTERN.test(normalized)) {
			clientError = { field: 'name', message: m.env_name_rule() };
			formEl?.querySelector<HTMLInputElement>('input[name="env-name"]')?.focus();
			return;
		}
		if (!envValue) {
			clientError = { field: 'value', message: m.env_value_needed() };
			formEl?.querySelector<HTMLInputElement>('input[name="env-value"]')?.focus();
			return;
		}
		clientError = null;
		void onSave?.();
	}
</script>

<section class={`sp-root ${className}`.trim()} aria-label={m.env_title()}>
	{#if loading}
		<StateBanner kind="loading" />
	{:else if loadError}
		<StateBanner
			kind="error"
			title={m.env_title()}
			detail={sanitizeUiError(loadError, m.action_failed())}
			actionLabel={onRetry ? m.action_retry() : undefined}
			onAction={onRetry}
		/>
	{:else if secrets}
		{#if secrets.secrets.length > 0}
			<ul class="sp-list" aria-label={m.env_title()}>
				{#each secrets.secrets as secret (secret.name)}
					<li class="sp-row">
						<div class="sp-head">
							<span class="sp-icon" aria-hidden="true">
								<Icon icon={KeyRound} size={14} />
							</span>
							<div class="sp-copy">
								<span class="sp-name">{secret.name}</span>
								<span class="sp-meta">
									{[m.env_updated({ when: ago(secret.updated_at, new Date()) }), secret.updated_by_name]
										.filter(Boolean)
										.join(' · ')}
								</span>
							</div>
						</div>
						<div class="sp-trail">
							<span class="sp-mask" aria-label="Hidden value">••••••</span>
							{#if secrets.can_edit && onRemove}
								<Button
									variant="ghost"
									size="sm"
									iconOnly
									ariaLabel={m.env_remove({ name: secret.name })}
									onclick={() => onRemove(secret.name)}
								>
									<Icon icon={Trash2} size={14} />
								</Button>
							{/if}
						</div>
					</li>
				{/each}
			</ul>
		{:else}
			<StateBanner
				kind="empty"
				title={m.env_title()}
				detail={m.env_none()}
			/>
		{/if}

		{#if secrets.can_edit}
			<form bind:this={formEl} class="sp-form-card" onsubmit={handleSubmit} novalidate>
				<div class="sp-form-body">
					<Input
						name="env-name"
						label={m.env_name()}
						bind:value={envName}
						placeholder="ADMIN_PIN"
						autocomplete="off"
						error={activeNameError}
						oninput={(val) => {
							clientError = null;
							onNameChange?.(val);
						}}
					/>
					<Input
						name="env-value"
						type="password"
						label={m.env_value()}
						placeholder="Enter value"
						bind:value={envValue}
						autocomplete="off"
						error={activeValueError}
						oninput={(val) => {
							clientError = null;
							onValueChange?.(val);
						}}
					/>
				</div>
				<div class="sp-form-foot">
					<Button
						type="submit"
						variant="primary"
						size="sm"
						loading={saving}
						disabled={!envName.trim() || !envValue}
					>
						<Icon icon={Plus} size={13} />
						<span>{m.env_add()}</span>
					</Button>
				</div>
			</form>
		{/if}

		<p class="sp-note">{m.env_note()}</p>
	{/if}
</section>

<style>
	.sp-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		color: var(--nv-text);
	}

	.sp-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.sp-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sp-head {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 10px;
	}

	.sp-row:last-child {
		border-bottom: 0;
	}

	.sp-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.sp-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.sp-name {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.sp-meta {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.sp-trail {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.sp-mask {
		padding: 2px 8px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-rail);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		letter-spacing: 0.12em;
		color: var(--nv-text-3);
	}

	.sp-form-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.sp-form-body {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
		padding: 14px;
	}

	.sp-form-foot {
		display: flex;
		justify-content: flex-end;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sp-form-foot :global(.nv-btn[data-variant='primary']:disabled) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border);
		color: var(--nv-text-3);
		opacity: 1;
	}

	.sp-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	@container (max-width: 480px) {
		.sp-row {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
		}

		.sp-trail {
			width: 100%;
			justify-content: space-between;
			padding-top: 8px;
			border-top: 1px solid var(--nv-border);
		}

		.sp-trail :global(.nv-btn) {
			min-width: 40px;
			min-height: 40px;
			border-radius: var(--nv-r-md);
		}

		.sp-root :global(.nv-input) {
			font-size: 16px;
			min-height: 44px;
		}

		.sp-form-body {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@container (max-width: 440px) {
		.sp-trail :global(.nv-btn) {
			min-width: 44px;
			min-height: 44px;
		}

		.sp-form-foot {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.sp-form-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
