<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { Waiting } from './waiting';

	type Props = { state: Waiting; name: string; onback?: () => void };
	let { state: waiting, name, onback }: Props = $props();

	const WORDS: Record<Waiting, () => string> = {
		next: () => m.waiting_next({ name }),
		after: () => m.waiting_after(),
		taken: () => m.waiting_taken({ name }),
	};
</script>

<div class="wn-root">
	<span class="wn-text" role="status">{WORDS[waiting]()}</span>
	{#if onback && waiting !== 'taken'}
		<button type="button" class="wn-back" onclick={onback}>{m.waiting_back()}</button>
	{/if}
</div>

<style>
	.wn-root {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 2px 10px;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.wn-back {
		position: relative;
		padding: 0;
		border: 0;
		background: none;
		color: var(--nv-text-2);
		font: inherit;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: var(--nv-border-strong);
		text-underline-offset: 3px;
		cursor: pointer;
		touch-action: manipulation;
	}

	.wn-back::after {
		position: absolute;
		inset: -13px -10px;
		content: '';
	}

	@media (hover: hover) and (pointer: fine) {
		.wn-back:hover {
			color: var(--nv-text);
		}
	}
</style>
