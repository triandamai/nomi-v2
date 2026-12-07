<script lang="ts">
	import { GitPullRequest, GitMerge } from '@lucide/svelte';
	import type { Issue } from '$lib/domain/types';

	let { issue, compact = false }: { issue: Issue; compact?: boolean } = $props();

	const tone = $derived.by(() => {
		if (issue.githubPrState === 'merged') return 'border-crew-iris/40 bg-crew-iris-bg text-crew-iris-ink';
		if (issue.githubPrState === 'open') return 'border-accent/40 bg-accent-bg text-accent';
		if (issue.githubPrState === 'closed') return 'border-danger/40 bg-danger-bg text-danger';
		return 'border-border bg-surface-2 text-text-2';
	});
</script>

{#if issue.githubPrUrl && issue.githubPrNumber}
	<a
		href={issue.githubPrUrl}
		target="_blank"
		rel="noopener"
		onclick={(e) => e.stopPropagation()}
		title={issue.githubPrTitle || `GitHub PR #${issue.githubPrNumber} (${issue.githubPrState || 'linked'})`}
		class={['inline-flex shrink-0 items-center gap-1 rounded-xs border px-1.5 py-0.5 font-mono text-[10px] leading-none whitespace-nowrap transition-opacity hover:opacity-85', tone]}
	>
		{#if issue.githubPrState === 'merged'}
			<GitMerge size={10} />
		{:else}
			<GitPullRequest size={10} />
		{/if}
		<span>#{issue.githubPrNumber}</span>
		{#if !compact && issue.githubPrState}
			<span class="capitalize">{issue.githubPrState}</span>
		{/if}
	</a>
{/if}
