<script lang="ts">
	import { tick } from 'svelte';
	import { Undo2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';
	import type { Restored } from './undo';

	type Props = { to: number; busy: boolean; onrestore: (to: number) => Promise<Restored>; onhistory?: () => void };
	let { to, busy, onrestore, onhistory }: Props = $props();

	let asking = $state(false);
	let going = $state(false);
	let tooSoon = $state(false);
	let answer = $state<Restored | null>(null);
	let start = $state<HTMLButtonElement>();
	let choices = $state<HTMLDivElement>();
	const panelId = $props.id();

	const WHY: Record<Exclude<Restored, 'done'>, () => string> = {
		building: () => m.undo_busy(),
		no_files: () => m.undo_no_files(),
		failed: () => m.canvas_restore_failed(),
	};
	const why = $derived(tooSoon && busy ? m.undo_busy() : answer === null || answer === 'done' ? null : WHY[answer]());

	async function open() {
		tooSoon = busy;
		if (busy) return;
		answer = null;
		asking = true;
		await tick();
		choices?.querySelector('button')?.focus();
	}

	async function close() {
		asking = false;
		answer = null;
		await tick();
		start?.focus();
	}

	async function go() {
		going = true;
		answer = await onrestore(to);
		going = false;
		if (answer !== 'failed') asking = false;
	}
</script>

{#if asking}
	<div class="ul-ask" role="group" aria-labelledby={panelId}>
		<p id={panelId} class="ul-text">
			<span>{m.undo_ask()}</span>
			<span>{m.undo_data_stays()}</span>
		</p>
		{#if why}<p class="ul-why" role="status">{why}</p>{/if}
		<div class="ul-choices" data-undo-choices bind:this={choices}>
			<Button size="sm" variant="primary" loading={going} onclick={() => void go()}>{m.undo_go()}</Button>
			<Button size="sm" variant="ghost" disabled={going} onclick={() => void close()}>{m.action_cancel()}</Button>
			{#if onhistory}<Button size="sm" variant="ghost" disabled={going} onclick={onhistory}>{m.undo_all_versions()}</Button>{/if}
		</div>
	</div>
{:else}
	<div class="ul-root">
		{#if answer !== 'no_files'}
			<button type="button" class="ul-start" bind:this={start} aria-disabled={busy} onclick={() => void open()}>
				<Icon icon={Undo2} size={14} />
				<span>{m.canvas_restore()}</span>
			</button>
		{/if}
		{#if why}<span class="ul-why" role="status">{why}</span>{/if}
	</div>
{/if}

<style>
	.ul-root {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 2px 12px;
	}

	.ul-start {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 0;
		border: 0;
		background: none;
		color: var(--nv-text-3);
		font: inherit;
		font-size: 12px;
		line-height: 1.5;
		cursor: pointer;
		touch-action: manipulation;
		transition: color var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ul-start::after {
		position: absolute;
		inset: -13px -8px;
		content: '';
	}

	.ul-start[aria-disabled='true'] {
		opacity: 0.55;
		cursor: default;
	}

	.ul-ask {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
	}

	.ul-text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		text-wrap: pretty;
	}

	.ul-text span + span {
		color: var(--nv-text-2);
	}

	.ul-why {
		margin: 0;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ul-choices {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	@media (hover: hover) and (pointer: fine) {
		.ul-start:not([aria-disabled='true']):hover {
			color: var(--nv-text);
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.ul-choices :global(button) {
			min-height: 44px;
		}
	}

	@container (max-width: 380px) {
		.ul-choices {
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
