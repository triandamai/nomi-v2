<script lang="ts">
	import { MousePointer2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type PeerCursorTone = 'teal' | 'orange' | 'violet' | 'blue';
	export type PeerCursorUnit = 'percent' | 'px';

	type Props = {
		name: string;
		x: number;
		y: number;
		unit?: PeerCursorUnit;
		tone?: PeerCursorTone;
		active?: boolean;
		class?: string;
	};

	let {
		name,
		x,
		y,
		unit = 'percent',
		tone = 'teal',
		active = true,
		class: className = '',
	}: Props = $props();

	const tx = $derived(unit === 'px' ? `${x}px` : `${x}%`);
	const ty = $derived(unit === 'px' ? `${y}px` : `${y}%`);
	const flipX = $derived(unit === 'percent' && x > 72);
</script>

<span
	aria-hidden="true"
	data-peer-cursor=""
	data-active={active ? 'true' : 'false'}
	class={`pcur-stage ${className}`.trim()}
>
	<span class="pcur-layer" style:transform={`translate3d(${tx}, ${ty}, 0)`}>
		<span
			data-peer-pointer=""
			data-tone={tone}
			data-flip-x={flipX ? 'true' : undefined}
			class="pcur-pointer"
		>
			<span class="pcur-arrow">
				<Icon icon={MousePointer2} size={16} />
			</span>
			<span class="pcur-pill">{name}</span>
		</span>
	</span>
</span>

<style>
	.pcur-stage {
		position: absolute;
		inset: 0;
		z-index: 10;
		overflow: clip;
		pointer-events: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.pcur-layer {
		position: absolute;
		inset: 0;
		opacity: 1;
		will-change: transform;
	}

	.pcur-stage[data-active='false'] .pcur-layer {
		opacity: 0;
	}

	@media (prefers-reduced-motion: no-preference) {
		.pcur-layer {
			transition:
				transform var(--nv-dur-fast) var(--nv-ease-out),
				opacity var(--nv-dur-base) var(--nv-ease-out);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pcur-layer {
			transition: opacity var(--nv-dur-fast) ease;
		}
	}

	.pcur-pointer {
		position: relative;
		display: inline-flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 2px;
		--pcur-bg: var(--nv-accent);
		--pcur-ink: var(--nv-accent-ink);
	}

	.pcur-pointer[data-tone='orange'] {
		--pcur-bg: var(--nv-warn-badge-bg);
		--pcur-ink: var(--nv-warn-badge-ink);
	}

	.pcur-pointer[data-tone='violet'] {
		--pcur-bg: var(--nv-violet);
		--pcur-ink: var(--nv-accent-ink);
	}

	.pcur-pointer[data-tone='blue'] {
		--pcur-bg: var(--nv-info);
		--pcur-ink: var(--nv-accent-ink);
	}

	:global([data-nv-root][data-theme='light']) .pcur-pointer[data-tone='teal'] {
		--pcur-bg: var(--nv-accent-text);
		--pcur-ink: var(--nv-accent-ink);
	}

	:global([data-nv-root][data-theme='light']) .pcur-pointer[data-tone='orange'] {
		--pcur-bg: color-mix(in oklab, var(--nv-warn) 74%, var(--nv-text));
		--pcur-ink: var(--nv-warn-badge-ink);
	}

	@media (prefers-color-scheme: light) {
		:global([data-nv-root][data-theme='system']) .pcur-pointer[data-tone='teal'] {
			--pcur-bg: var(--nv-accent-text);
			--pcur-ink: var(--nv-accent-ink);
		}

		:global([data-nv-root][data-theme='system']) .pcur-pointer[data-tone='orange'] {
			--pcur-bg: color-mix(in oklab, var(--nv-warn) 74%, var(--nv-text));
			--pcur-ink: var(--nv-warn-badge-ink);
		}
	}

	.pcur-arrow {
		display: inline-flex;
		color: var(--pcur-bg);
	}

	.pcur-pill {
		margin-inline-start: 12px;
		max-width: 150px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		padding: 2px 8px;
		border-radius: var(--nv-r-pill);
		background: var(--pcur-bg);
		color: var(--pcur-ink);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		line-height: 1.25;
		box-shadow: var(--nv-shadow-card);
	}

	.pcur-pointer[data-flip-x='true'] .pcur-pill {
		margin-inline-start: 0;
		transform: translateX(-100%);
	}
</style>
