<script lang="ts">
	import { ChevronDown, ChevronUp, SquareTerminal } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type ConsoleLine = {
		time: string;
		level: 'ok' | 'info' | 'err';
		text: string;
	};

	type Props = {
		open?: boolean;
		lines?: ConsoleLine[];
	};

	let {
		open = $bindable(true),
		lines = [
			{ time: '14:04:01', level: 'info', text: 'vite build · compiling 14 modules' },
			{ time: '14:04:03', level: 'ok', text: 'v3 built cleanly · svelte-check 0 errors (2.4s)' },
			{ time: '14:04:04', level: 'ok', text: 'Sandbox listening on https://warung-kopi.nomi.build' },
		],
	}: Props = $props();

	const errCount = $derived(lines.filter((l) => l.level === 'err').length);
</script>

<div class="bc-dock">
	<button type="button" class="bc-bar" aria-expanded={open} onclick={() => (open = !open)}>
		<span class="bc-left">
			<Icon icon={SquareTerminal} size={13} />
			<span>Console</span>
			<span class="bc-status" data-err={errCount > 0}>
				{errCount === 0 ? '0 errors' : `${errCount} errors`}
			</span>
		</span>
		<Icon icon={open ? ChevronDown : ChevronUp} size={13} />
	</button>

	{#if open}
		<div class="bc-body" data-nv-scroll>
			{#each lines as line, idx (idx)}
				<div class="bc-line" data-level={line.level}>
					<span class="bc-time">{line.time}</span>
					<span>{line.text}</span>
				</div>
			{/each}
		</div>
	{/if}
</div>

<style>
	.bc-dock {
		width: 100%;
		overflow: hidden;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.bc-bar {
		display: flex;
		width: 100%;
		height: 36px;
		align-items: center;
		justify-content: space-between;
		padding: 0 14px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		cursor: pointer;
	}

	.bc-left {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.bc-status {
		color: var(--nv-accent-text);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.bc-status[data-err='true'] {
		color: var(--nv-danger);
	}

	.bc-body {
		display: flex;
		max-height: 150px;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		padding: 8px 14px 12px;
		border-top: 1px solid var(--nv-border);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
	}

	.bc-line {
		display: flex;
		gap: 10px;
		color: var(--nv-text-2);
	}

	.bc-line[data-level='ok'] {
		color: var(--nv-accent-text);
	}

	.bc-line[data-level='err'] {
		color: var(--nv-danger);
	}

	.bc-time {
		color: var(--nv-text-3);
		flex-shrink: 0;
	}
</style>
