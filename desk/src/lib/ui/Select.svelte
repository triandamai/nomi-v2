<script lang="ts">
	// A native select dressed like the design system's TextField.
	type Option = { value: string | number; label: string };
	type Props = { label: string; name?: string; value?: string | number | null; options: Option[]; error?: string; disabled?: boolean; hideLabel?: boolean; onchange?: (v: string) => void };
	let { label, name, value = $bindable(''), options, error, disabled = false, hideLabel = false, onchange }: Props = $props();
	const id = $props.id();
</script>

<div class="flex w-full min-w-0 flex-col gap-1.5">
	<label for={id} class={hideLabel ? 'sr-only' : 'text-ui font-medium text-text'}>{label}</label>
	<select
		{id}
		{name}
		{disabled}
		bind:value
		onchange={(e) => onchange?.((e.currentTarget as HTMLSelectElement).value)}
		aria-invalid={error ? 'true' : undefined}
		class={['h-8.5 w-full min-w-0 rounded-sm border bg-surface px-1.5 text-ui text-text outline-none focus:border-accent focus:shadow-focus disabled:opacity-50', error ? 'border-danger' : 'border-border-strong']}
	>
		{#each options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
	</select>
	{#if error}<p class="text-caption text-danger">{error}</p>{/if}
</div>
