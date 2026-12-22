<script lang="ts">
	import { labelOf } from '$refs/categories';
	import type { RefCard } from '$server/search';

	let { refs, label }: { refs: RefCard[]; label: string } = $props();

	const NARROWEST = 0.5;
	const WIDEST = 2.4;
	const NOTE = 1.6;
	const TAKES_FULL_ROW_ON_PHONE = 1.2;
	const FIRST_ROWS = 12;

	const shapeOf = ({ width, height }: RefCard) => (width && height ? Math.min(WIDEST, Math.max(NARROWEST, width / height)) : NOTE);
</script>

<ul class="wall" aria-label={label}>
	{#each refs as ref, i (ref.id)}
		{@const shape = shapeOf(ref)}
		<li style:--shape={shape} class:wide={shape > TAKES_FULL_ROW_ON_PHONE}>
			<a href="/ref/{ref.id}" style:background-color={ref.colour}>
				{#if ref.width}
					<img src="/picture/{ref.id}/small" alt={ref.title} loading={i < FIRST_ROWS ? 'eager' : 'lazy'} decoding="async" />
					<span class="title" aria-hidden="true">{ref.title}</span>
				{:else}
					<span class="note">
						<span class="kind">{labelOf('kind', ref.kind)}</span>
						<strong>{ref.title}</strong>
						<span>{ref.take}</span>
					</span>
				{/if}
			</a>
		</li>
	{/each}
</ul>

<style>
	.wall {
		--row: 240px;
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.wall::after {
		content: '';
		flex: 1e6 1 0;
	}

	li {
		flex: var(--shape) 1 calc(var(--shape) * var(--row));
		max-width: calc(var(--shape) * var(--row) * 1.6);
	}

	a {
		position: relative;
		display: block;
		overflow: hidden;
		aspect-ratio: var(--shape);
		border-radius: var(--nv-r-md);
		background-color: var(--nv-surface-2);
		color: var(--nv-text);
		text-decoration: none;
		touch-action: manipulation;
	}

	a::after {
		content: '';
		position: absolute;
		inset: 0;
		border: 1px solid var(--nv-img-outline);
		border-radius: inherit;
		pointer-events: none;
	}

	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top;
		color: transparent;
	}

	.title {
		position: absolute;
		inset: auto 8px 8px;
		width: fit-content;
		max-width: calc(100% - 16px);
		overflow: hidden;
		padding: 4px 8px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-elevated);
		font-size: var(--nv-text-meta);
		text-overflow: ellipsis;
		white-space: nowrap;
		opacity: 0;
		transition: opacity var(--nv-dur-fast) ease;
	}

	a:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	a:focus-visible .title {
		opacity: 1;
	}

	@media (hover: hover) and (pointer: fine) {
		a:hover .title {
			opacity: 1;
		}
	}

	.note {
		display: flex;
		height: 100%;
		flex-direction: column;
		justify-content: flex-end;
		gap: 4px;
		padding: 16px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		text-wrap: pretty;
	}

	.note strong {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium);
	}

	.kind {
		margin-bottom: auto;
		font-size: var(--nv-text-meta);
	}

	@media (max-width: 640px) {
		.wall {
			display: grid;
			grid-auto-flow: dense;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.wall::after {
			display: none;
		}

		li {
			max-width: none;
		}

		li:not(.wide) a {
			aspect-ratio: 3 / 4;
		}

		.wide {
			grid-column: 1 / -1;
		}
	}
</style>
