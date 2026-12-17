<script lang="ts">
	import { ArrowRight, Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	type Props = {
		title: string;
		detail: string;
		time: string;
		agent?: CrewId;
		done?: boolean;
		onToggle?: () => void;
		onOpen?: () => void;
	};

	let {
		title,
		detail,
		time,
		agent = 'kala',
		done = $bindable(false),
		onToggle,
		onOpen,
	}: Props = $props();
</script>

<div class="ir-row" data-done={done}>
	<button
		type="button"
		class="ir-check"
		data-done={done}
		aria-label={done ? 'Mark undone' : 'Mark done'}
		onclick={() => {
			done = !done;
			onToggle?.();
		}}
	>
		{#if done}<Icon icon={Check} size={12} />{/if}
	</button>
	<Mascot {agent} size={20} live={false} />
	<div class="ir-copy">
		<span class="ir-title">{title}</span>
		<span class="ir-detail">{detail}</span>
	</div>
	<span class="ir-time">{time}</span>
	{#if onOpen}
		<button type="button" class="ir-open" onclick={() => onOpen?.()}>
			<span>Open</span>
			<Icon icon={ArrowRight} size={12} />
		</button>
	{/if}
</div>

<style>
	.ir-row {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
		padding: 13px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ir-row:last-child {
		border-bottom: 0;
	}

	.ir-row[data-done='true'] {
		opacity: 0.55;
	}

	.ir-check {
		position: relative;
		display: inline-flex;
		width: 22px;
		height: 22px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 6px;
		border: 1.5px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-accent-ink);
		cursor: pointer;
	}

	.ir-check::after {
		content: '';
		position: absolute;
		inset: -11px;
	}

	.ir-check[data-done='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.ir-copy {
		display: flex;
		min-width: 160px;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ir-title {
		font-size: 13.5px;
		font-weight: 500;
	}

	.ir-detail {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.ir-time {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ir-open {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}
</style>
