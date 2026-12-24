<script lang="ts">
	type Props = { name: string; src?: string | null; size?: number; square?: boolean };

	let { name, src, size = 32, square = false }: Props = $props();
	const initials = $derived(
		name
			.split(/\s+/)
			.filter(Boolean)
			.slice(0, square ? 1 : 2)
			.map((word) => [...word][0].toUpperCase())
			.join(''),
	);
</script>

<span class="fc" class:fc-square={square} style:--fc="{size}px" aria-hidden="true">{#if src}<img {src} alt="" />{:else}{initials}{/if}</span>

<style>
	.fc {
		display: inline-flex;
		width: var(--fc);
		height: var(--fc);
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: calc(var(--fc) * 0.36);
		font-weight: var(--nv-weight-medium);
	}

	.fc-square {
		border-radius: var(--nv-r-sm);
	}

	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
</style>
