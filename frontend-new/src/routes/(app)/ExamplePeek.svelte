<script lang="ts">
	import type { AppExample } from '$lib/home/examples';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	type Props = { example: AppExample; onuse: () => void; onclose: () => void };
	let { example, onuse, onclose }: Props = $props();
</script>

<Dialog open title={example.label} size="lg" {onclose}>
	<img class="ep-picture" src={example.picture} alt={m.home_example_made({ label: example.label })} width="1280" height="800" />
	<p class="ep-from">{m.home_example_from()}</p>
	<p class="ep-prompt">{example.prompt}</p>
	{#snippet footer()}
		<Button variant="primary" onclick={onuse}>{m.home_example_use()}</Button>
	{/snippet}
</Dialog>

<style>
	.ep-picture {
		display: block;
		width: 100%;
		height: auto;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}

	.ep-from {
		margin: 16px 0 4px;
		color: var(--nv-text-3);
		font-size: 12px;
	}

	.ep-prompt {
		margin: 0;
		color: var(--nv-text);
		font-size: 14px;
		line-height: 1.5;
		text-wrap: pretty;
	}
</style>
