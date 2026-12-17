<script lang="ts">
	import { Check, Folder, Search } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type ProjectItem = { id: string; name: string; workspace?: string };

	type Props = {
		open: boolean;
		projects: ProjectItem[];
		initialChosen?: string;
		onmove: (projectId: string) => void;
	};

	let { open = $bindable(false), projects, initialChosen, onmove }: Props = $props();

	let query = $state('');
	let chosen = $state<string | null>(null);
	const searchId = $props.id();

	$effect(() => {
		if (open) {
			query = '';
			chosen = initialChosen ?? null;
		}
	});

	const shown = $derived(
		projects.filter((project) => project.name.toLowerCase().includes(query.trim().toLowerCase())),
	);

	function confirm() {
		if (!chosen || chosen === initialChosen) return;
		open = false;
		onmove(chosen);
	}
</script>

<Dialog bind:open title={m.chat_move()} size="sm">
	<div class="cmd-root">
		<label for={searchId} class="cmd-search">
			<Icon icon={Search} size={15} />
			<input
				id={searchId}
				type="search"
				bind:value={query}
				placeholder={m.move_search()}
				aria-label={m.move_search()}
				class="cmd-search-input outline-none"
			/>
		</label>

		<div class="cmd-list" role="radiogroup" aria-label={m.chat_move()}>
			{#each shown as project (project.id)}
				<button
					type="button"
					role="radio"
					aria-checked={chosen === project.id}
					class="cmd-row"
					data-active={chosen === project.id}
					onclick={() => (chosen = project.id)}
				>
					<Icon icon={Folder} size={15} />
					<span class="cmd-copy">
						<span class="cmd-name font-mono">{project.name}</span>
						{#if project.workspace}
							<span class="cmd-sub">{project.workspace}</span>
						{/if}
					</span>
					{#if chosen === project.id}
						<span class="cmd-check"><Icon icon={Check} size={14} /></span>
					{/if}
				</button>
			{:else}
				<p class="cmd-empty">{m.move_none()}</p>
			{/each}
		</div>
	</div>

	{#snippet footer()}
		<Button variant="secondary" onclick={() => (open = false)}>
			<span>{m.action_cancel()}</span>
		</Button>
		<Button variant="primary" disabled={!chosen || chosen === initialChosen} onclick={confirm}>
			<span>{m.move_confirm()}</span>
		</Button>
	{/snippet}
</Dialog>

<style>
	.cmd-root {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.cmd-search {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 38px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
	}

	.cmd-search:focus-within {
		border-color: var(--nv-accent);
	}

	.cmd-search-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		font-size: 13.5px;
		color: var(--nv-text);
		font-family: inherit;
	}

	.cmd-search-input::placeholder {
		color: var(--nv-text-3);
	}

	.cmd-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		max-height: 280px;
		overflow-y: auto;
	}

	.cmd-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 10px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.cmd-row:hover {
		background: var(--nv-surface-2);
	}

	.cmd-row[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.cmd-copy {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.cmd-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cmd-sub {
		font-size: 11.5px;
		font-weight: 400;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cmd-check {
		display: inline-flex;
		flex-shrink: 0;
	}

	.cmd-empty {
		margin: 0;
		padding: 16px 4px;
		font-size: 13px;
		color: var(--nv-text-3);
		text-align: center;
	}
</style>
