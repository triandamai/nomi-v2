<script lang="ts">
	type Props = {
		size?: 'xs' | 'sm' | 'md' | 'lg';
		active?: boolean;
		class?: string;
	};
	let { size = 'sm', active = false, class: className }: Props = $props();
</script>

<span
	aria-hidden="true"
	class={[
		'aura-orb inline-block shrink-0 rounded-full',
		size === 'xs' && 'size-3.5',
		size === 'sm' && 'size-5',
		size === 'md' && 'size-9',
		size === 'lg' && 'size-12',
		active && 'aura-orb-active',
		className,
	]}
></span>

<style>
	.aura-orb {
		background-image:
			radial-gradient(circle at 26% 24% in oklab, var(--nm-aura-sky) 0%, transparent 58%),
			radial-gradient(circle at 78% 22% in oklab, var(--nm-aura-aqua) 0%, transparent 56%),
			radial-gradient(circle at 24% 76% in oklab, var(--nm-aura-orchid) 0%, transparent 58%),
			radial-gradient(circle at 76% 78% in oklab, var(--nm-aura-mint) 0%, transparent 60%),
			radial-gradient(circle at 50% 92% in oklab, var(--nm-aura-honey) 0%, var(--nm-aura-center) 85%);
		box-shadow:
			inset 0 0 0 1px light-dark(rgb(0 0 0 / 0.08), rgb(255 255 255 / 0.16)),
			0 2px 10px -2px color-mix(in oklab, var(--nm-aura-sky) 45%, transparent);
	}

	.aura-orb-active {
		animation: aura-orb-breathe 2.4s ease-in-out infinite;
	}

	@keyframes aura-orb-breathe {
		0%,
		100% {
			transform: scale(1);
			filter: saturate(1);
		}
		50% {
			transform: scale(1.07);
			filter: saturate(1.18);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.aura-orb-active {
			animation: none;
		}
	}
</style>
