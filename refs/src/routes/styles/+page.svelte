<script lang="ts">
	import SiteShell from '$refs/components/SiteShell.svelte';

	let { data } = $props();

	const amount = (total: number) => `${total.toLocaleString('en')} design${total === 1 ? '' : 's'}`;
</script>

<svelte:head><title>Styles · Sora references</title></svelte:head>

<SiteShell>
	<div class="page" data-nv-scroll>
		<h1 class="sr-only">Styles</h1>
		<ul>
			{#each data.folders as { key, label, total, covers } (key)}
				<li>
					<a href="/?folder={key}">
						<span class="covers" aria-hidden="true">
							{#each covers as { id, colour } (id)}
								<img src="/picture/{id}/small" alt="" decoding="async" style:background-color={colour} />
							{/each}
						</span>
						<strong>{label}</strong>
						<span>{amount(total)}</span>
					</a>
				</li>
			{/each}
		</ul>
	</div>
</SiteShell>

<style>
	.page {
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px calc(40px + env(safe-area-inset-bottom));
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
		font-variant-numeric: tabular-nums;
		text-decoration: none;
		touch-action: manipulation;
	}

	.covers {
		display: grid;
		overflow: hidden;
		aspect-ratio: 12 / 5;
		grid-template: repeat(2, minmax(0, 1fr)) / minmax(0, 2fr) minmax(0, 1fr);
		gap: 2px;
		margin-bottom: 10px;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface-2);
	}

	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top;
		transition: opacity var(--nv-dur-fast) ease;
	}

	img:first-child {
		grid-row: 1 / -1;
	}

	strong {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium);
	}

	a:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 4px;
		border-radius: var(--nv-r-lg);
	}

	@media (hover: hover) and (pointer: fine) {
		a:hover img {
			opacity: 0.85;
		}
	}

	@media (max-width: 768px) {
		.page {
			padding-inline: 16px;
		}
	}
</style>
