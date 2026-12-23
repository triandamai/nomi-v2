<script lang="ts" module>
	export type WorkEntryState = 'planned' | 'running' | 'waiting' | 'done' | 'quiet' | 'failed' | 'stopped';
</script>

<script lang="ts">
	import { Check, CircleAlert, Clock, Minus, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	type Props = {
		name: string;
		time: string;
		label: string;
		state?: WorkEntryState;
		status?: string;
		agent?: CrewId;
		roomy?: boolean;
		selected?: boolean;
		onOpen: () => void;
	};

	let { name, time, label, state = 'planned', status, agent, roomy = false, selected = false, onOpen }: Props = $props();

	const MARK = { planned: Clock, waiting: CircleAlert, done: Check, quiet: Check, failed: X, stopped: Minus } as const;
</script>

<button type="button" class="we" data-state={state} data-roomy={roomy} data-selected={selected} aria-label={label} onclick={onOpen}>
	{#if agent}<Mascot {agent} size={roomy ? 32 : 16} live={roomy} mood={state === 'running' ? 'thinking' : 'idle'} />{/if}
	<span class="we-body">
		<span class="we-top">
			<span class="we-mark" aria-hidden="true">
				{#if state === 'running'}<span class="we-pulse"></span>{:else}<Icon icon={MARK[state]} size={12} />{/if}
			</span>
			<span>{time}</span>
		</span>
		<span class="we-name">{name}</span>
		{#if status}<span class="we-status">{status}</span>{/if}
	</span>
</button>

<style>
	.we {
		display: flex;
		width: 100%;
		min-width: 0;
		gap: 8px;
		padding: 8px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-family: var(--nv-font-sans);
		text-align: start;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.we-body {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.we-top {
		display: flex;
		align-items: center;
		gap: 4px;
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.we-mark {
		display: inline-flex;
		width: 12px;
		height: 12px;
		align-items: center;
		justify-content: center;
	}

	.we-name {
		font-size: 13px;
		display: -webkit-box;
		overflow: hidden;
		font-weight: var(--nv-weight-medium);
		line-height: 18px;
		overflow-wrap: anywhere;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.we-status {
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-2);
	}

	.we:not([data-state='planned']) .we-name {
		color: var(--nv-text);
	}

	.we[data-state='done'] {
		background: var(--nv-surface-2);
	}

	.we[data-state='done'] .we-mark {
		color: var(--nv-accent-text);
	}

	.we[data-state='running'] {
		border-color: transparent;
		background: var(--nv-accent-soft);
	}

	.we[data-state='waiting'] {
		border-color: transparent;
		background: var(--nv-warn-soft);
	}

	.we[data-state='waiting'] .we-mark,
	.we[data-state='waiting'] .we-status {
		color: var(--nv-warn);
	}

	.we[data-state='failed'] .we-mark,
	.we[data-state='failed'] .we-status {
		color: var(--nv-danger);
	}

	.we-pulse {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		animation: we-pulse 1.4s var(--nv-ease-in-out) infinite alternate;
	}

	@keyframes we-pulse {
		to {
			opacity: 0.35;
			transform: scale(0.7);
		}
	}

	.we[data-roomy='true'] {
		gap: 12px;
		padding: 12px;
		border-color: transparent;
		border-radius: var(--nv-r-lg);
		background: transparent;
	}

	.we[data-roomy='true'] .we-name {
		font-size: 14px;
		line-height: 20px;
	}

	.we[data-selected='true'] {
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular);
	}

	.we[data-roomy='true'][data-selected='true'] {
		background: var(--nv-surface);
	}

	@media (hover: hover) and (pointer: fine) {
		.we:hover {
			border-color: var(--nv-border-strong);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.we-pulse {
			animation: none;
		}
	}
</style>
