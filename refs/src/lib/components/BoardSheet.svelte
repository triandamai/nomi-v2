<script lang="ts">
	import type { Snippet } from 'svelte';
	import { BOARD, CORNER, isDesign, slotsIn, TITLE, type Layout, type Slot, type Tile } from '$refs/moodboard';
	import type { BoardDesign } from '$server/boards';

	type Props = { title: string; layout: Layout; designs: Record<string, BoardDesign>; heading?: Snippet; over?: Snippet<[at: number, tile: Tile | null]> };
	let { title, layout, designs, heading, over }: Props = $props();

	const across = (length: number) => `${(length / BOARD.width) * 100}%`;
	const down = (length: number) => `${(length / BOARD.height) * 100}%`;
	const boxOf = ({ x, y, width, height }: Slot) => `left:${across(x)};top:${down(y)};width:${across(width)};height:${down(height)}`;

	const keyOf = (tile: Tile | null, at: number) => (isDesign(tile) ? tile.ref : `${tile ? tile.colour : 'empty'}-${at}`);
	const places = $derived(slotsIn(layout.template).map((slot, at) => ({ at, slot, tile: layout.tiles[at], key: keyOf(layout.tiles[at], at) })));
</script>

<div class="frame">
	<div class="sheet" style:aspect-ratio="{BOARD.width} / {BOARD.height}" style:--unit="calc(100cqw / {BOARD.width})" style:--corner={CORNER} style:--title-size={TITLE.size}>
		<div class="title" style="left:{across(TITLE.left)};top:{down(TITLE.top)};width:{across(TITLE.width)}">
			{#if heading}{@render heading()}{:else}{title}{/if}
		</div>
		{#each places as { at, slot, tile, key } (key)}
			<div class="place" class:empty={!tile} data-place={at} data-key={key} style={boxOf(slot)}>
				{#if isDesign(tile)}
					<img
						src="/picture/{tile.ref}/small"
						alt={over ? '' : designs[tile.ref].title}
						style:object-position="{tile.x * 100}% {tile.y * 100}%"
						style:background-color={designs[tile.ref].palette[0]}
						loading="lazy"
						decoding="async"
						draggable="false"
					/>
				{:else if tile}
					<span class="colour" style:background-color={tile.colour}></span>
				{/if}
				{@render over?.(at, tile)}
			</div>
		{/each}
	</div>
</div>

<style>
	.frame {
		container-type: inline-size;
	}

	.sheet {
		position: relative;
		background: #fff;
		color: #111;
	}

	.title {
		position: absolute;
		font-size: calc(var(--title-size) * var(--unit));
		font-weight: 600;
		letter-spacing: -0.03em;
		line-height: 1.08;
		overflow-wrap: anywhere;
	}

	.place {
		position: absolute;
		overflow: hidden;
		border-radius: calc(var(--corner) * var(--unit));
	}

	.empty {
		background: #f1f1f1;
	}

	img,
	.colour {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		color: transparent;
	}
</style>
