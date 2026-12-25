<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { ActionResult } from '@sveltejs/kit';
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';

	type Props = {
		action: string;
		name: string;
		label: string;
		button: string;
		type?: 'text' | 'email';
		placeholder?: string;
		value?: string;
		error?: string;
		onresult?: (result: ActionResult) => void;
		children?: Snippet;
	};
	let { action, name, label, button, type = 'text', placeholder, value = '', error, onresult, children }: Props = $props();

	const id = $props.id();
	let sending = $state(false);
</script>

<form
	method="POST"
	{action}
	use:enhance={() => {
		sending = true;
		return async ({ result, update }) => {
			await update();
			onresult?.(result);
			sending = false;
		};
	}}
>
	<label for={id}>{label}</label>
	<div class="row">
		<Input {id} {type} {name} {placeholder} autocomplete="off" {value} {error} required />
		<Button type="submit" loading={sending}>{button}</Button>
	</div>
	{#if children}<div class="more">{@render children()}</div>{/if}
</form>

<style>
	form {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin-bottom: 24px;
	}

	label {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
	}

	.row {
		display: flex;
		align-items: flex-start;
		gap: 8px;
	}

	.row > :global(:first-child) {
		flex: 1;
	}

	.more {
		padding-top: 6px;
	}

	@media (max-width: 480px) {
		.row {
			flex-direction: column;
			align-items: stretch;
		}

		.row > :global(:first-child) {
			flex: none;
		}
	}
</style>
