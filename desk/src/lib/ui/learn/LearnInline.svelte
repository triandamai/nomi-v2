<script lang="ts">
	import type { MdInline } from '$lib/domain/markdown';
	import Self from './LearnInline.svelte';

	let { nodes }: { nodes: MdInline[] } = $props();
</script>

{#each nodes as node, at (at)}{#if node.type === 'text'}{node.text}{:else if node.type === 'strong'}<strong class="font-medium"><Self nodes={node.children} /></strong>{:else if node.type === 'em'}<em><Self nodes={node.children} /></em>{:else if node.type === 'strike'}<del class="text-text-3"><Self nodes={node.children} /></del>{:else if node.type === 'code'}<code class="rounded-xs bg-surface-2 px-1 py-0.5 font-mono text-[0.875em]">{node.text}</code>{:else}{@const external = /^https?:/i.test(node.href)}<a href={node.href} target={external ? '_blank' : undefined} rel={external ? 'noreferrer' : undefined} class="underline decoration-border-strong underline-offset-3 hover:decoration-text"><Self nodes={node.children} /></a>{/if}{/each}
