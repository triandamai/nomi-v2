<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import BoardSheet from '$refs/components/BoardSheet.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import { refsOn } from '$refs/moodboard';

	let { data } = $props();

	const about = (count: number, by: string | null) => `${count} design${count === 1 ? '' : 's'}${by ? ` · ${by}` : ''}`;
</script>

<svelte:head><title>Moodboards · Sora references</title></svelte:head>

{#snippet newBoard()}
	<form method="POST" use:enhance><Button type="submit" size="sm">New moodboard</Button></form>
{/snippet}

<SiteShell actions={data.boards.length ? newBoard : undefined}>
	{#if data.boards.length}
		<div class="page" data-nv-scroll>
			<h1 class="sr-only">Moodboards</h1>
			<ul>
				{#each data.boards as board (board.id)}
					<li>
						<a href="/boards/{board.id}">
							<span class="mini" aria-hidden="true"><BoardSheet title={board.title} layout={board} designs={board.designs} /></span>
							<strong>{board.title}</strong>
							<span>{about(refsOn(board.tiles).length, board.madeBy)}</span>
						</a>
					</li>
				{/each}
			</ul>
		</div>
	{:else}
		<Quiet line="No moodboards yet." heading>{@render newBoard()}</Quiet>
	{/if}
</SiteShell>

<style>
	.page {
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px 40px;
	}

	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(360px, 100%), 1fr));
		gap: 28px 20px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	a {
		display: flex;
		flex-direction: column;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		text-decoration: none;
		touch-action: manipulation;
	}

	.mini {
		overflow: hidden;
		margin-bottom: 10px;
		border-radius: var(--nv-r-lg);
		outline: 1px solid var(--nv-border);
	}

	strong {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium);
		overflow-wrap: anywhere;
	}

	a:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 4px;
		border-radius: var(--nv-r-lg);
	}

	@media (max-width: 768px) {
		.page {
			padding-inline: 16px;
		}
	}
</style>
