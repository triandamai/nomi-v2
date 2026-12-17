<script lang="ts">
	import { ArrowUp } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = {
		value: string;
		version?: string;
		onsave: (text: string) => void;
		oncancel: () => void;
	};
	let { value, version, onsave, oncancel }: Props = $props();

	const initial = () => value;
	let text = $state(initial());
	const changed = $derived(text.trim() !== '' && text.trim() !== value.trim());

	function focus(field: HTMLTextAreaElement) {
		field.focus();
		field.setSelectionRange(field.value.length, field.value.length);
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			oncancel();
		} else if (event.key === 'Enter' && (event.metaKey || event.ctrlKey) && changed) {
			event.preventDefault();
			onsave(text.trim());
		}
	}
</script>

<div class="cme-wrap">
	<div class="cme-box">
		<textarea
			use:focus
			bind:value={text}
			{onkeydown}
			aria-label={m.msg_edit()}
			rows="2"
			class="cme-field"
		></textarea>
		<div class="cme-foot">
			<span class="cme-hint">{version ? m.edit_hint({ version }) : m.edit_hint_new()}</span>
			<span class="cme-acts">
				<Button variant="ghost" size="sm" onclick={oncancel}>{m.action_cancel()}</Button>
				<Button variant="primary" size="sm" disabled={!changed} onclick={() => onsave(text.trim())}>
					<span>{m.edit_save()}</span>
					<Icon icon={ArrowUp} size={13} />
				</Button>
			</span>
		</div>
	</div>
</div>

<style>
	.cme-wrap {
		display: flex;
		width: 100%;
		justify-content: flex-end;
	}

	.cme-box {
		display: flex;
		width: min(560px, 100%);
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-accent);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-sm);
	}

	.cme-field {
		width: 100%;
		resize: none;
		field-sizing: content;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-family: inherit;
		font-size: var(--nv-text-body);
		line-height: 1.55;
		outline: none;
	}

	.cme-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.cme-hint {
		flex: 1 1 180px;
		min-width: 0;
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.cme-acts {
		margin-inline-start: auto;
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}
</style>
