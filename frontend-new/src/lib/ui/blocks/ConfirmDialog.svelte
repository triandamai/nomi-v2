<script lang="ts">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '../primitives/Button.svelte';
	import Dialog from '../primitives/Dialog.svelte';

	type Props = {
		open: boolean;
		title: string;
		body?: string;
		confirm: string;
		cancel?: string;
		danger?: boolean;
		busy?: boolean;
		disabled?: boolean;
		error?: string;
		onconfirm: () => void;
		onclose: () => void;
		children?: Snippet;
	};

	let { open, title, body, confirm, cancel = m.action_cancel(), danger = false, busy = false, disabled = false, error, onconfirm, onclose, children }: Props = $props();
	const id = $props.id();
</script>

<Dialog {open} {title} size="sm" onclose={() => !busy && onclose()}>
	<form
		{id}
		class="cd"
		onsubmit={(event) => {
			event.preventDefault();
			if (!busy && !disabled) onconfirm();
		}}
	>
		{#if body}<p>{body}</p>{/if}
		{@render children?.()}
		{#if error}<p class="cd-error" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<Button disabled={busy} onclick={onclose}>{cancel}</Button>
		<Button variant={danger ? 'danger' : 'primary'} type="submit" form={id} loading={busy} {disabled}>{confirm}</Button>
	{/snippet}
</Dialog>

<style>
	.cd {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	p {
		margin: 0;
		font-size: var(--nv-text-md);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.cd-error {
		font-size: 13px;
		color: var(--nv-danger);
	}
</style>
