<script lang="ts">
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	let { title, children }: { title: string; children: Snippet } = $props();

	let dialog = $state<HTMLDialogElement>();

	export const open = () => dialog?.showModal();
	export const close = () => dialog?.close();
</script>

<dialog bind:this={dialog} aria-label={title} onclick={(event) => event.target === dialog && close()}>
	<div class="window">
		<header>
			<h2>{title}</h2>
			<Button variant="ghost" size="sm" iconOnly ariaLabel="Close" onclick={close}><Icon icon={X} /></Button>
		</header>
		{@render children()}
	</div>
</dialog>

<style>
	dialog {
		width: min(480px, calc(100vw - 32px));
		max-height: min(560px, calc(100dvh - 64px));
		margin: auto;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: 20px;
		background: var(--nv-elevated);
		box-shadow:
			0 0 0 1px var(--nv-border),
			var(--nv-shadow-float);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 0.6);
	}

	.window {
		display: flex;
		max-height: inherit;
		flex-direction: column;
	}

	header {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		padding: 12px 12px 8px 20px;
	}

	h2 {
		margin: 0;
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium);
	}
</style>
