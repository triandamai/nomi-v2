<script lang="ts">
	type Props = {
		checked?: boolean;
		label: string;
		disabled?: boolean;
		class?: string;
		onchange?: (checked: boolean) => void;
	};

	let {
		checked = $bindable(false),
		label,
		disabled = false,
		class: className = '',
		onchange,
	}: Props = $props();
</script>

<button
	type="button"
	role="switch"
	aria-checked={checked}
	aria-label={label}
	{disabled}
	class={`nv-switch ${className}`.trim()}
	data-checked={checked}
	onclick={() => {
		const next = !checked;
		checked = next;
		onchange?.(next);
	}}
>
	<span class="nv-thumb" aria-hidden="true"></span>
</button>

<style>
	.nv-switch {
		position: relative;
		display: inline-flex;
		align-items: center;
		width: 38px;
		height: 22px;
		padding: 2px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.nv-switch[data-checked='true'] {
		background: var(--nv-accent);
		border-color: var(--nv-accent);
	}

	.nv-thumb {
		width: 16px;
		height: 16px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text);
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.nv-switch[data-checked='true'] .nv-thumb {
		background: var(--nv-accent-ink);
		transform: translateX(16px);
	}

	.nv-switch:disabled {
		opacity: 0.42;
		cursor: not-allowed;
	}

	.nv-switch::after {
		content: '';
		position: absolute;
		inset: -11px -3px;
	}
</style>
