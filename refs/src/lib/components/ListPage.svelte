<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, about, children }: { title: string; about: string; children: Snippet } = $props();
</script>

<div class="page" data-nv-scroll>
	<div class="column">
		<h1>{title}</h1>
		<p>{about}</p>
		{@render children()}
	</div>
</div>

<style>
	.page {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px calc(32px + env(safe-area-inset-bottom));
	}

	.column {
		max-width: 640px;
		margin-inline: auto;
	}

	h1 {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
	}

	p {
		margin: 4px 0 20px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
	}

	.column :global(ul) {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.column :global(li) {
		display: flex;
		min-height: 56px;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		border-top: 1px solid var(--nv-border);
		font-size: var(--nv-text-body);
	}

	.column :global(li > div) {
		display: flex;
		min-width: 0;
		flex-direction: column;
		overflow-wrap: anywhere;
	}

	.column :global(li strong) {
		font-weight: var(--nv-weight-medium);
	}

	.column :global(li span) {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
	}

	@media (max-width: 768px) {
		.page {
			padding-inline: 16px;
		}
	}
</style>
