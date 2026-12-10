<script lang="ts">
	type Props = {
		shape?: 'line' | 'card' | 'circle';
		width?: string;
		height?: string;
		class?: string;
	};

	let {
		shape = 'line',
		width = '100%',
		height,
		class: className = '',
	}: Props = $props();

	const resolvedHeight = $derived(
		height ?? (shape === 'circle' ? '36px' : shape === 'card' ? '120px' : '14px'),
	);
	const resolvedWidth = $derived(shape === 'circle' && width === '100%' ? resolvedHeight : width);
</script>

<span
	aria-hidden="true"
	class={`nv-skel ${className}`.trim()}
	data-shape={shape}
	style:width={resolvedWidth}
	style:height={resolvedHeight}
></span>

<style>
	.nv-skel {
		display: block;
		border-radius: var(--nv-r-xs);
		background: linear-gradient(
			90deg,
			var(--nv-surface) 0%,
			var(--nv-surface-2) 50%,
			var(--nv-surface) 100%
		);
		background-size: 220% 100%;
		animation: nv-skel-wave 1.8s ease-in-out infinite;
	}

	.nv-skel[data-shape='card'] {
		border-radius: var(--nv-r-lg);
	}

	.nv-skel[data-shape='circle'] {
		border-radius: var(--nv-r-pill);
	}

	@keyframes nv-skel-wave {
		0% {
			background-position: 100% 0;
		}
		100% {
			background-position: -100% 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.nv-skel {
			animation: none;
			background: var(--nv-surface-2);
		}
	}
</style>
