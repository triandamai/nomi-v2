<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Check, ChevronDown, ChevronRight, Copy, Monitor, Smartphone, Tablet } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type ViewportMode = 'desktop' | 'tablet' | 'mobile';

	type Props = {
		title: string;
		code?: string;
		responsive?: boolean;
		align?: 'center' | 'stretch';
		onCopy?: () => void;
		children: Snippet;
	};

	let {
		title,
		code,
		responsive = false,
		align = 'center',
		onCopy,
		children,
	}: Props = $props();

	let showCode = $state(false);
	let copied = $state(false);
	let viewport = $state<ViewportMode>('desktop');

	function copyCode() {
		if (!code) return;
		void navigator.clipboard?.writeText(code).catch(() => undefined);
		copied = true;
		onCopy?.();
		setTimeout(() => {
			copied = false;
		}, 1800);
	}
</script>

<section class="sp-section">
	<div class="sp-head">
		<h2 class="sp-title">{title}</h2>
		{#if responsive}
			<div class="sp-vp" role="radiogroup" aria-label="Preview viewport">
				<button
					type="button"
					role="radio"
					aria-checked={viewport === 'desktop'}
					aria-label="Desktop width"
					class="sp-vp-btn"
					data-active={viewport === 'desktop'}
					onclick={() => (viewport = 'desktop')}
				>
					<Icon icon={Monitor} size={13} />
					<span>Desktop</span>
				</button>
				<button
					type="button"
					role="radio"
					aria-checked={viewport === 'tablet'}
					aria-label="Tablet width"
					class="sp-vp-btn"
					data-active={viewport === 'tablet'}
					onclick={() => (viewport = 'tablet')}
				>
					<Icon icon={Tablet} size={13} />
					<span>Tablet</span>
				</button>
				<button
					type="button"
					role="radio"
					aria-checked={viewport === 'mobile'}
					aria-label="Mobile width"
					class="sp-vp-btn"
					data-active={viewport === 'mobile'}
					onclick={() => (viewport = 'mobile')}
				>
					<Icon icon={Smartphone} size={13} />
					<span>Mobile</span>
				</button>
			</div>
		{/if}
	</div>

	<div class="sp-card">
		<div class="sp-canvas" data-align={align}>
			<div class="sp-frame" data-vp={responsive ? viewport : 'desktop'}>
				{@render children()}
			</div>
		</div>

		{#if code}
			<div class="sp-bar">
				<button type="button" class="sp-toggle" aria-expanded={showCode} onclick={() => (showCode = !showCode)}>
					<Icon icon={showCode ? ChevronDown : ChevronRight} size={13} />
					<span>{showCode ? 'Hide code' : 'Show code'}</span>
				</button>
				<button type="button" class="sp-copy" onclick={copyCode}>
					<Icon icon={copied ? Check : Copy} size={12} />
					<span>{copied ? 'Copied' : 'Copy code'}</span>
				</button>
			</div>

			{#if showCode}
				<pre class="sp-code" data-nv-scroll><code>{code}</code></pre>
			{/if}
		{/if}
	</div>
</section>

<style>
	.sp-section {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
	}

	.sp-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.sp-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text-2);
	}

	.sp-vp {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 3px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sp-vp-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 26px;
		padding: 0 9px;
		border-radius: 6px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.sp-vp-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
	}

	.sp-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sp-canvas {
		display: flex;
		width: 100%;
		min-height: 140px;
		padding: 28px 20px;
		justify-content: center;
		align-items: center;
		background: var(--nv-bg);
	}

	.sp-canvas[data-align='stretch'] {
		align-items: stretch;
	}

	.sp-frame {
		display: flex;
		width: 100%;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		transition: max-width 200ms var(--nv-ease-out);
	}

	.sp-frame[data-vp='tablet'] {
		max-width: 720px;
		padding: 16px;
		border-radius: 14px;
		border: 1px dashed var(--nv-border-strong);
		background: var(--nv-rail);
	}

	.sp-frame[data-vp='mobile'] {
		max-width: 390px;
		padding: 12px;
		border-radius: 18px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		box-shadow: var(--nv-shadow-card);
	}

	.sp-bar {
		display: flex;
		height: 38px;
		align-items: center;
		justify-content: space-between;
		padding-inline: 12px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sp-toggle,
	.sp-copy {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 28px;
		padding: 0 8px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	@media (hover: hover) {
		.sp-toggle:hover,
		.sp-copy:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.sp-code {
		margin: 0;
		max-height: 300px;
		overflow: auto;
		padding: 14px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		line-height: 1.55;
	}

	@media (max-width: 640px) {
		.sp-canvas {
			padding: 18px 12px;
		}

		.sp-vp-btn span {
			display: none;
		}
	}
</style>
