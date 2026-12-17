<script lang="ts">
	import { onMount } from 'svelte';
	import { ArrowUp } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = {
		value: string;
		version: string;
		onsave: (text: string) => void;
		oncancel: () => void;
	};

	let { value, version, onsave, oncancel }: Props = $props();

	const initial = () => value;
	let draft = $state(initial());
	let field: HTMLTextAreaElement | undefined = $state();
	const ready = $derived(draft.trim() !== '' && draft.trim() !== value.trim());

	onMount(() => {
		field?.focus();
		field?.setSelectionRange(draft.length, draft.length);
	});

	function save() {
		if (ready) onsave(draft.trim());
	}
</script>

<div data-editor class="mme-card">
	<textarea
		bind:this={field}
		bind:value={draft}
		aria-label={m.message_edit_field()}
		rows="2"
		onkeydown={(event) => {
			if (event.key === 'Escape') oncancel();
			else if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
				event.preventDefault();
				save();
			}
		}}
		class="mme-input outline-none"
	></textarea>
	<div class="mme-foot">
		<span class="mme-version">{version}</span>
		<div class="mme-actions">
			<Button variant="secondary" size="sm" onclick={oncancel}>{m.action_cancel()}</Button>
			<Button variant="primary" size="sm" disabled={!ready} onclick={save}>
				<span>{m.composer_send()}</span>
				<Icon icon={ArrowUp} size={13} />
			</Button>
		</div>
	</div>
</div>

<style>
	.mme-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-accent);
		background: var(--nv-surface);
	}

	.mme-input {
		width: 100%;
		max-height: 180px;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-family: inherit;
		font-size: 16px;
		line-height: 1.45;
	}

	.mme-foot {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mme-version {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.mme-actions {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}
</style>
