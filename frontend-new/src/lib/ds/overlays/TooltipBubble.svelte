<script lang="ts">
	type Props = { label: string; shortcut?: string; id?: string; element?: HTMLElement; [attribute: string]: unknown };
	let { label, shortcut, id, element = $bindable(), ...rest }: Props = $props();
</script>

<span
	bind:this={element}
	{id}
	role="tooltip"
	{...rest}
	class={['pointer-events-none inline-flex items-center gap-2 rounded-sm bg-text px-2.5 py-1 text-micro font-medium text-bg shadow-popover', rest.class as string | undefined]}
>
	{label}
	{#if shortcut}<span class="text-micro opacity-70 tabular-nums">{shortcut}</span>{/if}
</span>
