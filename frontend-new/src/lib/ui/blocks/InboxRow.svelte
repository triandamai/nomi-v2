<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	type Props = {
		title: string;
		detail?: string;
		time?: string;
		agent?: CrewId;
		initials?: string;
		unread?: boolean;
		muted?: boolean;
		busy?: boolean;
		markReadLabel?: string;
		onOpen?: () => void;
		onMarkRead?: () => void;
		actions?: Snippet;
		menu?: Snippet;
		children?: Snippet;
	};

	let {
		title,
		detail = '',
		time = '',
		agent = 'nomi',
		initials,
		unread = false,
		muted = false,
		busy = false,
		markReadLabel = 'Mark read',
		onOpen,
		onMarkRead,
		actions,
		menu,
		children,
	}: Props = $props();
</script>

<article class="ir" aria-label={title} aria-busy={busy} data-unread={unread} data-muted={muted} data-opens={!!onOpen}>
	<div class="ir-line">
		<span class="ir-who" aria-hidden="true">
			{#if initials}
				<span class="ir-initials">{initials}</span>
			{:else}
				<Mascot {agent} size={20} live={false} />
			{/if}
		</span>
		<div class="ir-copy">
			<h3 class="ir-title">
				{#if onOpen}
					<button type="button" class="ir-open" onclick={() => onOpen?.()}>{title}</button>
				{:else}
					{title}
				{/if}
			</h3>
			{#if detail}<p class="ir-detail" data-clamp={!!onOpen}>{detail}</p>{/if}
		</div>
		<div class="ir-side">
			{#if time}<span class="ir-time">{time}</span>{/if}
			{#if menu}
				{@render menu()}
			{:else if unread && onMarkRead}
				<button type="button" class="ir-dot" aria-label={markReadLabel} title={markReadLabel} onclick={() => onMarkRead?.()}>
					<span class="ir-dot-mark"></span>
					<span class="ir-dot-check"><Icon icon={Check} size={14} /></span>
				</button>
			{:else if !actions}
				<span class="ir-dot-space"></span>
			{/if}
		</div>
		{#if actions}
			<div class="ir-acts">{@render actions()}</div>
		{/if}
	</div>
	{#if children}
		<div class="ir-more">{@render children()}</div>
	{/if}
</article>

<style>
	.ir {
		container-type: inline-size;
		position: relative;
		width: 100%;
		min-width: 0;
		background: var(--nv-surface);
	}

	.ir-line {
		display: grid;
		grid-template-columns: 24px minmax(0, 1fr) auto auto;
		align-items: center;
		column-gap: 12px;
		padding: 12px 16px;
	}

	.ir-who {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
	}

	.ir-initials {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium);
		letter-spacing: -0.04em;
	}

	.ir-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 0;
	}

	.ir-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-regular);
		line-height: 1.4;
		color: var(--nv-text);
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}

	.ir[data-unread='true'] .ir-title,
	.ir-line:has(.ir-acts) .ir-title {
		font-weight: var(--nv-weight-medium);
	}

	.ir[data-muted='true'] .ir-title {
		color: var(--nv-text-2);
	}

	.ir-open {
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		font: inherit;
		text-align: start;
		overflow-wrap: anywhere;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.ir-open::after {
		content: '';
		position: absolute;
		inset: 0;
	}

	.ir-open:focus-visible {
		outline: none;
	}

	.ir-open:focus-visible::after {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.ir-detail {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ir-detail[data-clamp='true'] {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.ir-side {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.ir-time {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.ir-dot,
	.ir-dot-space {
		width: 24px;
		height: 24px;
		flex-shrink: 0;
	}

	.ir-dot {
		position: relative;
		z-index: 1;
		display: inline-grid;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: none;
		color: var(--nv-text-2);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.ir-dot::before {
		content: '';
		position: absolute;
		inset: -10px;
	}

	.ir-dot:focus-visible {
		outline: 2px solid var(--nv-accent);
	}

	.ir-dot-mark,
	.ir-dot-check {
		grid-area: 1 / 1;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.ir-dot-mark {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.ir-dot-check {
		display: inline-flex;
		opacity: 0;
	}

	.ir-dot:focus-visible .ir-dot-mark {
		opacity: 0;
	}

	.ir-dot:focus-visible .ir-dot-check {
		opacity: 1;
	}

	.ir-acts {
		position: relative;
		z-index: 1;
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.ir-acts :global(.nv-btn) {
		font-size: var(--nv-text-control);
	}

	.ir-acts :global(.nv-btn[data-variant='secondary']) {
		background: transparent;
		box-shadow: none;
		color: var(--nv-text-2);
	}

	.ir-acts :global(.nv-btn[data-variant='primary']) {
		border-color: color-mix(in oklab, var(--nv-accent) 28%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ir-more {
		position: relative;
		z-index: 1;
		padding: 0 16px 12px 52px;
	}

	@media (hover: hover) and (pointer: fine) {
		.ir[data-opens='true']:hover {
			background: var(--nv-surface-2);
		}

		.ir-dot:hover {
			background: var(--nv-surface-hover);
		}

		.ir-dot:hover .ir-dot-mark {
			opacity: 0;
		}

		.ir-dot:hover .ir-dot-check {
			opacity: 1;
		}
	}

	@container (max-width: 640px) {
		.ir-line {
			grid-template-columns: 24px minmax(0, 1fr) auto;
			row-gap: 12px;
		}

		.ir-line:has(.ir-acts) .ir-side {
			align-self: start;
			margin-top: 4px;
		}

		.ir-acts {
			grid-column: 2 / -1;
		}
	}

	@container (max-width: 440px) {
		.ir-line {
			padding: 12px;
		}

		.ir-acts {
			grid-column: 1 / -1;
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.ir-acts :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.ir-acts :global(.nv-btn:last-child:nth-child(odd)) {
			grid-column: 1 / -1;
		}

		.ir-more {
			padding: 0 12px 12px 48px;
		}
	}
</style>
