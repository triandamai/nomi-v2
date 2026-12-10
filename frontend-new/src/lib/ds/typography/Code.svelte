<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		block?: boolean;
		class?: string;
		children: Snippet;
	};
	let { block = false, class: className, children }: Props = $props();
</script>

{#if block}
	<pre class={['m-0 overflow-x-auto rounded-md bg-surface-subtle p-4 font-mono text-caption leading-code text-text', className]}><code>{@render children()}</code></pre>
{:else}
	<code class={['rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro break-words text-text', className]}>{@render children()}</code>
{/if}
