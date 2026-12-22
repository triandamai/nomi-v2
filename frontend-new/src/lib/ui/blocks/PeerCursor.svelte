<script lang="ts">
	export type PeerCursorTone = 'teal' | 'orange' | 'violet' | 'blue';
	export type PeerCursorUnit = 'percent' | 'px';

	const PEER_TONES: readonly PeerCursorTone[] = ['teal', 'orange', 'violet', 'blue'];

	function toneForPeer(peerName: string): PeerCursorTone {
		let hash = 0;
		for (let i = 0; i < peerName.length; i += 1) {
			hash = (hash * 31 + peerName.charCodeAt(i)) >>> 0;
		}
		return PEER_TONES[hash % PEER_TONES.length];
	}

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
		tone,
		active = true,
		class: className = '',
	}: Props = $props();

	const tx = $derived(unit === 'px' ? `${x}px` : `${x}%`);
	const ty = $derived(unit === 'px' ? `${y}px` : `${y}%`);
	const flipX = $derived(unit === 'percent' && x > 72);
	const resolvedTone = $derived(tone ?? toneForPeer(name));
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
			data-tone={resolvedTone}
			data-flip-x={flipX ? 'true' : undefined}
			class="pcur-pointer"
		>
			<span class="pcur-arrow">
				<svg width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
					<path
						d="M2.2 1.8L13.4 6.6L8.2 8.4L6.4 13.6L2.2 1.8Z"
						fill="currentColor"
						stroke="var(--nv-bg)"
						stroke-width="1.25"
						stroke-linejoin="round"
					/>
				</svg>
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
		gap: 0;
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
		line-height: 0;
		color: var(--pcur-bg);
	}

	.pcur-pill {
		margin-inline-start: 10px;
		margin-top: -3px;
		max-width: 150px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		padding: 2px 8px;
		border-radius: var(--nv-r-pill);
		background: var(--pcur-bg);
		color: var(--pcur-ink);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		box-shadow: var(--nv-shadow-card);
	}

	.pcur-pointer[data-flip-x='true'] .pcur-pill {
		margin-inline-start: 0;
		transform: translateX(calc(-100% + 4px));
	}
</style>
