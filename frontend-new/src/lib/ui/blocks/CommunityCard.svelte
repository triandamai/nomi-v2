<script lang="ts">
	import { Globe, Sparkles } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		name: string;
		author: string;
		category: string;
		thumbnail?: string | null;
		blurb?: string | null;
		host?: string | null;
		busy?: boolean;
		actionLabel?: string;
		href?: string;
		onclick?: () => void;
	};

	let {
		name,
		author,
		category,
		thumbnail = null,
		blurb = null,
		host = null,
		busy = false,
		actionLabel,
		href,
		onclick,
	}: Props = $props();
</script>

{#snippet face()}
	<div class="cc-media">
		{#if thumbnail}
			<img src={thumbnail} alt="{name} preview" class="cc-img" width="640" height="360" loading="lazy" decoding="async" />
		{:else}
			<div class="cc-sheet" aria-hidden="true">
				<div class="cc-chrome">
					<span class="cc-dots">
						<span></span>
						<span></span>
						<span></span>
					</span>
					{#if host}
						<span class="cc-host">
							<Icon icon={Globe} size={12} />
							<span>{host}</span>
						</span>
					{/if}
				</div>
				<div class="cc-sheet-body">
					{#if blurb}
						<span class="cc-sheet-blurb">{blurb}</span>
					{:else}
						<span class="cc-sheet-title">{name}</span>
					{/if}
				</div>
				{#if busy}
					<span class="cc-busy-pill">
						<Icon icon={Sparkles} size={12} />
					</span>
				{/if}
			</div>
		{/if}
	</div>
	<div class="cc-meta">
		<span class="cc-name">{name}</span>
		<div class="cc-subrow">
			<span class="cc-author">{author}</span>
			<span class="cc-tag">{category}</span>
		</div>
	</div>
{/snippet}

{#if href}
	<a class="cc-card" {href} target="_blank" rel="noopener noreferrer" aria-label={actionLabel} {onclick}>{@render face()}</a>
{:else}
	<button type="button" class="cc-card" disabled={busy} aria-busy={busy} aria-label={actionLabel} {onclick}>{@render face()}</button>
{/if}

<style>
	.cc-card {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-decoration: none;
		text-align: start;
		cursor: pointer;
	}

	.cc-card:disabled {
		opacity: 0.65;
		cursor: progress;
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
		.cc-card:hover:not(:disabled) .cc-media {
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

	.cc-sheet {
		display: flex;
		width: 100%;
		height: 100%;
		flex-direction: column;
		background: var(--nv-surface);
	}

	.cc-chrome {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 28px;
		padding-inline: 10px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.cc-dots {
		display: inline-flex;
		gap: 4px;
		flex-shrink: 0;
	}

	.cc-dots span {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.cc-host {
		display: inline-flex;
		min-width: 0;
		align-items: center;
		gap: 4px;
		font-size: 10.5px;
		color: var(--nv-text-3);
	}

	.cc-host span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cc-sheet-body {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		justify-content: center;
		gap: 5px;
		padding: 12px 14px;
	}

	.cc-sheet-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.cc-sheet-blurb {
		display: -webkit-box;
		overflow: hidden;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.cc-busy-pill {
		position: absolute;
		top: 6px;
		inset-inline-end: 8px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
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
		font-weight: var(--nv-weight-medium, 500);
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
