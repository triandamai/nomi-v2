<script lang="ts">
	import { CircleAlert, Ellipsis, FileX, Paperclip, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		name: string;
		status: 'uploading' | 'ready' | 'failed' | 'rejected' | 'warning';
		detail: string;
		progress?: number;
		thumb?: string;
		removeLabel: string;
		retryLabel?: string;
		moreLabel?: string;
		onremove: () => void;
		onretry?: () => void;
		onpreview?: () => void;
		onmore?: () => void;
	};

	let {
		name,
		status,
		detail,
		progress = 0,
		thumb,
		removeLabel,
		retryLabel,
		moreLabel = 'File options',
		onremove,
		onretry,
		onpreview,
		onmore,
	}: Props = $props();

	const icon = $derived(status === 'rejected' ? FileX : status === 'failed' || status === 'warning' ? CircleAlert : Paperclip);
	const retryAria = $derived(retryLabel ? (retryLabel.includes(name) ? retryLabel : `${retryLabel} ${name}`) : '');
	const removeAria = $derived(removeLabel.includes(name) ? removeLabel : `${removeLabel} ${name}`);

	function chipKeys(node: HTMLElement) {
		node.tabIndex = 0;
		function handleKeydown(event: KeyboardEvent) {
			if (event.target !== node) return;
			if (event.key === 'Backspace' || event.key === 'Delete') {
				event.preventDefault();
				onremove();
			}
		}
		node.addEventListener('keydown', handleKeydown);
		return {
			destroy() {
				node.removeEventListener('keydown', handleKeydown);
			},
		};
	}
</script>

<span class="fc" use:chipKeys data-file-chip={status} data-status={status} role="group" aria-label={name}>
	{#if onpreview}
		<button type="button" class="fc-main fc-main-btn" onclick={onpreview}>
			{#if thumb}
				<img src={thumb} alt="" class="fc-thumb" />
			{:else}
				<span class="fc-icon" aria-hidden="true"><Icon {icon} size={13} /></span>
			{/if}
			<span class="fc-copy">
				<span class="fc-name">{name}</span>
				<span class="fc-detail">{detail}</span>
			</span>
		</button>
	{:else}
		<span class="fc-main">
			{#if thumb}
				<img src={thumb} alt="" class="fc-thumb" />
			{:else}
				<span class="fc-icon" aria-hidden="true"><Icon {icon} size={13} /></span>
			{/if}
			<span class="fc-copy">
				<span class="fc-name">{name}</span>
				<span class="fc-detail">{detail}</span>
			</span>
		</span>
	{/if}
	{#if status === 'failed' && onmore}
		<button type="button" class="fc-remove" aria-label={moreLabel} title={moreLabel} onclick={onmore}>
			<Icon icon={Ellipsis} size={13} />
		</button>
	{:else if status === 'failed' && onretry && retryLabel}
		<button type="button" class="fc-retry" aria-label={retryAria} onclick={onretry}>{retryLabel}</button>
	{/if}
	<button type="button" class="fc-remove" aria-label={removeAria} title={removeLabel} onclick={onremove}>
		<Icon icon={X} size={12} />
	</button>
	{#if status === 'uploading'}
		<span class="fc-track" aria-hidden="true"><span class="fc-fill" style:transform={`scaleX(${Math.min(Math.max(progress, 0), 1)})`}></span></span>
	{/if}
</span>

<style>
	.fc {
		position: relative;
		display: inline-flex;
		max-width: 100%;
		min-width: 0;
		align-items: center;
		gap: 8px;
		overflow: hidden;
		padding: 6px 6px 6px 8px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.fc[data-status='failed'],
	.fc[data-status='rejected'] {
		border-color: color-mix(in oklab, var(--nv-danger) 40%, var(--nv-border));
	}

	.fc-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.fc[data-status='failed'] .fc-icon,
	.fc[data-status='rejected'] .fc-icon {
		color: var(--nv-danger);
	}

	.fc[data-status='warning'] .fc-icon {
		color: var(--nv-warn);
	}

	.fc-main {
		display: inline-flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.fc-main-btn {
		border: 0;
		padding: 0;
		background: transparent;
		text-align: left;
		cursor: pointer;
	}

	.fc-thumb {
		width: 28px;
		height: 28px;
		border-radius: 6px;
		object-fit: cover;
		flex-shrink: 0;
	}

	.fc-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 1px;
	}

	.fc-name {
		max-width: 22ch;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.fc-detail {
		max-width: 28ch;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.fc[data-status='failed'] .fc-detail,
	.fc[data-status='rejected'] .fc-detail {
		color: var(--nv-danger);
	}

	.fc-retry {
		flex-shrink: 0;
		padding: 3px 8px;
		border-radius: 7px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.fc-retry:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.fc-retry:hover {
			border-color: var(--nv-border-strong);
		}
	}

	.fc-remove {
		position: relative;
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.fc-remove:active {
		transform: scale(0.92);
	}

	@media (hover: hover) and (pointer: fine) {
		.fc-remove:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.fc-remove::after {
		position: absolute;
		inset: -11px;
		content: '';
	}

	.fc-track {
		position: absolute;
		inset-inline: 0;
		bottom: 0;
		height: 2px;
		background: var(--nv-border);
	}

	.fc-fill {
		display: block;
		height: 100%;
		background: var(--nv-accent);
		transform-origin: left center;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}
</style>
