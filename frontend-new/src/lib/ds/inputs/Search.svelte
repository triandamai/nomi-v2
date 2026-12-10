<script lang="ts">
	import { Search as SearchIcon } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';
	import Kbd from '../actions/Kbd.svelte';

	type Props = { placeholder: string; value?: string; shortcut?: string; label?: string; plain?: boolean; oninput?: (value: string) => void };
	let { placeholder, value = $bindable(''), shortcut, label, plain = false, oninput }: Props = $props();
</script>

<label class={['flex h-9 w-full items-center gap-2 rounded-sm bg-surface-subtle text-text-3 shadow-card transition-surface focus-within:bg-surface focus-within:shadow-focus', plain ? 'px-2.5' : 'px-3']}>
	<Icon icon={SearchIcon} size={14} />
	<input
		type="search"
		{placeholder}
		aria-label={label ?? placeholder}
		bind:value
		oninput={() => oninput?.(value)}
		class="min-w-0 flex-1 bg-transparent text-phone sm:text-ui text-text outline-none placeholder:text-text-3"
	/>
	{#if shortcut && plain}<span class="text-micro text-text-3 tabular-nums">{shortcut}</span>{:else if shortcut}<Kbd keys={shortcut} />{/if}
</label>
