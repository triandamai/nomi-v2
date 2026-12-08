<script lang="ts">
	import { Bot } from '@lucide/svelte';
	import { isAgentLive } from '$lib/domain/agent-work';
	import type { Issue } from '$lib/domain/types';
	import { timeAgo } from '$lib/ui/ws';

	let { issue }: { issue: Pick<Issue, 'agentName' | 'agentState' | 'agentNote' | 'agentUpdatedAt'> } = $props();

	const live = $derived(isAgentLive(issue));
	const blocked = $derived(issue.agentState === 'blocked' && Boolean(issue.agentName));
	const title = $derived(
		[`${issue.agentName} ${blocked ? 'blocked' : 'working'}`, issue.agentNote, issue.agentUpdatedAt ? `updated ${timeAgo(issue.agentUpdatedAt)}` : '']
			.filter(Boolean)
			.join(' · '),
	);
</script>

{#if live || blocked}
	<span
		{title}
		class={[
			'inline-flex max-w-32 shrink-0 items-center gap-1 rounded-xs border px-1.5 py-0.5 font-mono text-[10px] leading-none whitespace-nowrap',
			blocked ? 'border-danger/40 bg-danger-bg text-danger' : 'border-accent/40 bg-accent-bg text-accent',
		]}
	>
		{#if blocked}
			<Bot size={10} />
		{:else}
			<span class="relative inline-flex size-1.5 shrink-0" aria-hidden="true">
				<span class="absolute inset-0 rounded-full bg-accent opacity-60 motion-safe:animate-ping"></span>
				<span class="relative inline-flex size-1.5 rounded-full bg-accent"></span>
			</span>
		{/if}
		<span class="truncate">{issue.agentName}</span>
		<span class="sr-only">{blocked ? 'blocked' : 'working'}</span>
	</span>
{/if}
