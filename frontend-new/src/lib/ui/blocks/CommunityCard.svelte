<script lang="ts">
	type Props = {
		name: string;
		author: string;
		category: string;
		thumbnail: string;
		onclick?: () => void;
	};

	let { name, author, category, thumbnail, onclick }: Props = $props();
</script>

<button type="button" class="cc-card" {onclick}>
	<div class="cc-media">
		<img src={thumbnail} alt="{name} preview" class="cc-img" loading="lazy" />
	</div>
	<div class="cc-meta">
		<span class="cc-name">{name}</span>
		<div class="cc-subrow">
			<span class="cc-author">{author}</span>
			<span class="cc-tag">{category}</span>
		</div>
	</div>
</button>

<style>
	.cc-card {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.cc-media {
		position: relative;
		width: 100%;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		border-radius: 12px;
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		transition: transform 140ms ease, box-shadow 140ms ease;
	}

	@media (hover: hover) {
		.cc-card:hover .cc-media {
			transform: translateY(-2px);
			box-shadow: var(--nv-shadow-card);
		}
	}

	.cc-img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top center;
	}

	.cc-meta {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
		padding-inline: 2px;
	}

	.cc-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		font-weight: 600;
	}

	.cc-subrow {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.cc-author {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.cc-tag {
		flex-shrink: 0;
		padding: 2px 7px;
		border-radius: 6px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 11px;
		color: var(--nv-text-2);
	}
</style>
