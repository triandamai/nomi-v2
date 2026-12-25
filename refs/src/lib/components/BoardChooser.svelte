<script lang="ts">
	import { goto } from '$app/navigation';
	import Button from '$lib/ui/primitives/Button.svelte';
	import BoardSheet from '$refs/components/BoardSheet.svelte';
	import SmallWindow from '$refs/components/SmallWindow.svelte';
	import type { Board } from '$server/boards';

	let win = $state<SmallWindow>();
	let refs: string[] = [];
	let boards = $state.raw<Board[]>();
	let problem = $state('');
	let adding = $state(false);

	export async function open(chosen: string[]) {
		refs = chosen;
		problem = '';
		win?.open();
		await load();
	}

	async function load() {
		problem = '';
		try {
			const answer = await fetch('/boards/choose');
			if (!answer.ok) throw new Error();
			boards = await answer.json();
		} catch {
			problem = 'Couldn’t load your moodboards.';
		}
	}

	async function add(board?: string) {
		adding = true;
		problem = '';
		try {
			const response = await fetch('/boards/choose', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ refs, board }) });
			const answer = await response.json();
			if (answer.id) await goto(`/boards/${answer.id}`);
			else problem = answer.problem ?? 'Couldn’t add this. Try again.';
		} catch {
			problem = 'Couldn’t add this. Check your connection.';
		} finally {
			adding = false;
		}
	}
</script>

<SmallWindow bind:this={win} title="Add to a moodboard">
	<div class="body" aria-busy={adding || !boards} data-nv-scroll>
		{#if problem}<p role="alert">{problem}</p>{/if}
		<Button size="lg" width="full" disabled={adding} onclick={() => add()}>New moodboard</Button>
		<ul>
			{#each boards ?? [] as board (board.id)}
				<li>
					<button type="button" disabled={adding} onclick={() => add(board.id)}>
						<span class="mini" aria-hidden="true"><BoardSheet title={board.title} layout={board} designs={board.designs} /></span>
						<span class="name">{board.title}</span>
					</button>
				</li>
			{/each}
		</ul>
	</div>
</SmallWindow>

<style>
	.body {
		display: flex;
		min-height: 0;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		padding: 0 20px 20px;
	}

	ul {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	p {
		margin: 0;
		color: var(--nv-danger);
	}

	button {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 14px;
		padding: 8px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
	}

	.mini {
		width: 112px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: var(--nv-r-sm);
		outline: 1px solid var(--nv-border);
	}

	.name {
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
