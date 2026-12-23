<script lang="ts">
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { labelOf } from '$refs/categories';
	import { GAP_SHARE, ROWS_PER_COLUMN_WIDTH, rowSpan, type Columns } from '$refs/columns';
	import type { Pick } from '$refs/pick';
	import type { RefCard } from '$server/search';

	let { refs, label, columns, pick }: { refs: RefCard[]; label: string; columns: Columns; pick?: Pick } = $props();

	const FIRST_ROWS = 12;
</script>

{#snippet face(ref: RefCard, i: number)}
	{#if ref.width}
		<img src="/picture/{ref.id}/small" alt={ref.title} loading={i < FIRST_ROWS ? 'eager' : 'lazy'} decoding="async" draggable={!pick} />
		<span class="title" aria-hidden="true">{ref.title}</span>
	{:else}
		<span class="note">
			<span class="kind">{labelOf('kind', ref.kind)}</span>
			<strong>{ref.title}</strong>
			<span>{ref.take}</span>
		</span>
	{/if}
{/snippet}

<div class="frame" style:--wide={columns.wide} style:--phone={columns.phone} style:--rows={ROWS_PER_COLUMN_WIDTH} style:--gap-share={GAP_SHARE}>
	<ul class="wall" aria-label={label}>
		{#each refs as ref, i (ref.id)}
			<li style:grid-row-end="span {rowSpan(ref.width, ref.height)}">
				{#if pick}
					<button
						type="button"
						class="card"
						style:background-color={ref.colour}
						aria-pressed={pick.has(ref.id)}
						disabled={!ref.width}
						onclick={() => pick.toggle(ref)}
						onpointerdown={(event) => pick.grab?.(event, ref)}
					>
						{@render face(ref, i)}
						<span class="mark" aria-hidden="true"><Icon icon={Check} size={14} /></span>
					</button>
				{:else}
					<a href="/ref/{ref.id}" class="card" style:background-color={ref.colour}>{@render face(ref, i)}</a>
				{/if}
			</li>
		{/each}
	</ul>
</div>

<style>
	.frame {
		--columns: var(--wide);
		container-type: inline-size;
	}

	.wall {
		--column: calc(100cqw / (var(--columns) + (var(--columns) - 1) * var(--gap-share)));
		--gap: calc(var(--column) * var(--gap-share));
		display: grid;
		grid-auto-flow: dense;
		grid-auto-rows: calc(var(--column) / var(--rows));
		grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
		column-gap: var(--gap);
		margin: 0 0 calc(var(--gap) * -1);
		padding: 0;
		list-style: none;
	}

	li {
		min-height: 0;
		padding-bottom: var(--gap);
	}

	.card {
		position: relative;
		display: block;
		overflow: hidden;
		width: 100%;
		height: 100%;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-xl);
		background-color: var(--nv-surface-2);
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		text-decoration: none;
		touch-action: manipulation;
	}

	.card::after {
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
		inset: auto 12px 12px;
		width: fit-content;
		max-width: calc(100% - 24px);
		overflow: hidden;
		padding: 5px 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-elevated);
		font-size: var(--nv-text-meta);
		text-overflow: ellipsis;
		white-space: nowrap;
		opacity: 0;
		transition: opacity var(--nv-dur-fast) ease;
	}

	a.card:focus-visible .title {
		opacity: 1;
	}

	@media (hover: hover) and (pointer: fine) {
		a.card:hover .title {
			opacity: 1;
		}
	}

	button {
		cursor: pointer;
		user-select: none;
		-webkit-tap-highlight-color: transparent;
	}

	button:disabled {
		cursor: default;
		opacity: 0.4;
	}

	.mark {
		position: absolute;
		right: 8px;
		bottom: 8px;
		display: inline-flex;
		width: 24px;
		height: 24px;
		align-items: center;
		justify-content: center;
		border: 2px solid #fff;
		border-radius: var(--nv-r-pill);
		background: rgb(0 0 0 / 0.25);
		box-shadow: 0 0 0 1px rgb(0 0 0 / 0.2);
		color: transparent;
	}

	[aria-pressed='true'] .mark {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	[aria-pressed='true'] img {
		opacity: 0.6;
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
		.frame {
			--columns: var(--phone);
		}

		.card {
			border-radius: var(--nv-r-lg);
		}
	}
</style>
