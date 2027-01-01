<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowLeft, ChevronLeft } from '@lucide/svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '../primitives/Button.svelte';

	export type AuthShellMember = { agent: CrewId; name: string; role: string };

	type Props = {
		layout: 'editorial' | 'centered' | 'steps';
		homeHref: string;
		homeLabel: string;
		crew?: AuthShellMember[];
		progress?: { step: number; total: number; label: string };
		back?: { href: string; label: string };
		previewLabel?: string;
		top?: Snippet;
		footer?: Snippet;
		actions?: Snippet;
		preview?: Snippet;
		children: Snippet;
	};

	let { layout, homeHref, homeLabel, crew = [], progress, back, previewLabel, top, footer, actions, preview, children }: Props = $props();

	const steps = $derived(layout === 'steps');
	const editorial = $derived(layout === 'editorial');
	const filled = $derived(progress ? Math.min(1, Math.max(0, progress.step / progress.total)) : 1);
</script>

{#snippet home()}
	<a class="as-home" href={homeHref} aria-label={homeLabel}>
		<img
			class="as-logo as-logo-light"
			src="/brand/nomi-logo-light.webp"
			alt="Nomi"
			width="78"
			height="22"
			decoding="sync"
			fetchpriority="high"
		/>
		<img
			class="as-logo as-logo-dark"
			src="/brand/nomi-logo-dark.webp"
			alt="Nomi"
			width="78"
			height="22"
			decoding="sync"
			fetchpriority="high"
		/>
	</a>
{/snippet}

<div class="as-root">
	{#if steps}
		<div class="as-frame" data-layout="steps">
			<div class="as-sheet">
				{#if progress}
					<div class="as-edge-track" aria-hidden="true"><span class="as-fill" style:--as-filled={filled}></span></div>
				{/if}
				<div class="as-corner" data-has-progress={Boolean(progress)}>
					{#if back}
						<a class="as-mobile-back" href={back.href} aria-label={back.label}>
							<Icon icon={ChevronLeft} size={18} />
						</a>
					{/if}
					<div class="as-main-home">{@render home()}</div>
					{#if progress || top}
						<div class="as-top">
							{#if progress}
								<div class="as-progress" role="group" aria-label={progress.label}>
									<div class="as-track" aria-hidden="true"><span class="as-fill" style:--as-filled={filled}></span></div>
									<p class="as-step" aria-current="step">{progress.label}</p>
								</div>
							{/if}
							{#if top}{@render top()}{/if}
						</div>
					{/if}
				</div>
				<main class="as-body">
					<div class="as-column">
						{@render children()}
					</div>
				</main>
				{#if back || actions}
					<div class="as-bar">
						<div class="as-bar-inner">
							{#if back}
								<div class="as-bar-back">
									<Button variant="ghost" size="lg" href={back.href}><Icon icon={ArrowLeft} size={15} /><span>{back.label}</span></Button>
								</div>
							{/if}
							{#if actions}<div class="as-actions">{@render actions()}</div>{/if}
						</div>
					</div>
				{/if}
			</div>

			{#if preview}
				<aside class="as-sheet as-preview-sheet" aria-label={previewLabel}>
					<div class="as-aura" data-nv-aura-backdrop aria-hidden="true"></div>
					<div class="as-preview">{@render preview()}</div>
				</aside>
			{/if}
		</div>
	{:else}
		<div class="as-stage" data-layout={layout}>
			<div class="as-aura" data-nv-aura-backdrop aria-hidden="true"></div>
			<header class="as-stage-top">
				{@render home()}
				{#if top}<div class="as-top">{@render top()}</div>{/if}
			</header>

			<main class="as-stage-main">
				<div class="as-stage-col">
					{@render children()}
				</div>
			</main>

			{#if (editorial && crew.length > 0) || footer}
				<footer class="as-stage-bottom">
					{#if editorial && crew.length > 0}
						<div class="as-crew-strip" aria-hidden="true">
							{#each crew as member (member.agent)}
								<span class="as-crew-pill">
									<Mascot agent={member.agent} size={16} live={false} />
									<span>{member.name}</span>
								</span>
							{/each}
						</div>
					{/if}
					{#if footer}
						<div class="as-stage-foot">{@render footer()}</div>
					{/if}
				</footer>
			{/if}
		</div>
	{/if}
</div>

<style>
	.as-root {
		display: flex;
		min-height: 100svh;
		flex-direction: column;
		overflow-x: clip;
		container: auth / inline-size;
		color: var(--nv-text);
	}

	.as-stage {
		position: relative;
		isolation: isolate;
		display: flex;
		min-height: 100svh;
		flex: 1;
		flex-direction: column;
		overflow-x: clip;
		background: var(--nv-bg);
	}

	.as-stage-top {
		display: flex;
		min-height: 56px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-block-start: env(safe-area-inset-top);
		padding-inline: 24px 16px;
	}

	.as-stage-main {
		display: flex;
		min-height: 0;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 16px 20px 24px;
	}

	.as-stage-col {
		width: 100%;
		max-width: 380px;
	}

	.as-stage-bottom {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
		gap: 14px;
		padding: 12px 20px calc(24px + env(safe-area-inset-bottom));
	}

	.as-crew-strip {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 6px;
	}

	.as-crew-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 5px 10px 5px 7px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: color-mix(in oklab, var(--nv-surface) 80%, transparent);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.as-stage-foot {
		display: flex;
		justify-content: center;
		color: var(--nv-text-3);
		font-size: 12.5px;
		text-align: center;
	}

	.as-frame {
		display: flex;
		flex: 1;
		gap: var(--nv-shell-inset);
		padding: var(--nv-shell-inset);
		background: var(--nv-rail);
	}

	.as-sheet {
		position: relative;
		isolation: isolate;
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: clip;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
	}

	.as-aura {
		position: absolute;
		inset: 0;
		z-index: -1;
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
	}

	.as-corner {
		display: flex;
		min-height: 56px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-block-start: env(safe-area-inset-top);
		padding-inline: 16px 8px;
	}

	.as-main-home {
		display: contents;
	}

	.as-mobile-back {
		display: none;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		text-decoration: none;
		transition:
			background-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.as-edge-track {
		position: absolute;
		inset-block-start: 0;
		inset-inline: 0;
		z-index: 2;
		height: 3px;
		overflow: hidden;
		background: var(--nv-surface-2);
	}

	.as-mobile-back:active {
		transform: scale(0.95);
	}

	.as-bar-back {
		display: inline-flex;
		flex-shrink: 0;
		margin-inline-start: -16px;
	}

	.as-progress {
		display: inline-flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
		padding-inline-end: 6px;
	}

	.as-progress .as-track {
		display: none;
	}

	.as-home {
		display: inline-flex;
		min-height: 44px;
		flex-shrink: 0;
		align-items: center;
		color: var(--nv-text);
		text-decoration: none;
	}

	.as-logo {
		display: block;
		height: 22px;
		width: auto;
	}

	.as-logo-dark {
		display: none;
	}

	:global([data-theme='dark']) .as-logo-light {
		display: none;
	}

	:global([data-theme='dark']) .as-logo-dark {
		display: block;
	}

	.as-top {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
		margin-inline-start: auto;
	}

	.as-body {
		display: flex;
		min-height: 0;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 16px clamp(20px, 5cqi, 48px) 32px;
	}

	.as-column {
		display: flex;
		width: 100%;
		max-width: 460px;
		flex-direction: column;
		gap: 24px;
	}

	.as-bar {
		position: sticky;
		bottom: 0;
		z-index: 1;
		flex-shrink: 0;
		padding: 14px clamp(20px, 5cqi, 48px) calc(16px + env(safe-area-inset-bottom));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.as-bar-inner {
		display: flex;
		width: 100%;
		max-width: 460px;
		margin-inline: auto;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.as-track {
		flex: 1;
		height: 4px;
		min-width: 48px;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.as-fill {
		display: block;
		height: 100%;
		border-radius: inherit;
		background: var(--nv-accent);
		transform: scaleX(var(--as-filled));
		transform-origin: left center;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	:global([dir='rtl']) .as-fill {
		transform-origin: right center;
	}

	.as-step {
		flex-shrink: 0;
		margin: 0;
		color: var(--nv-text-3);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}

	.as-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 10px;
		margin-inline-start: auto;
	}

	.as-preview-sheet {
		display: none;
		background: var(--nv-bg);
	}

	.as-preview {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 48px clamp(24px, 4cqi, 56px);
	}

	@container auth (max-width: 768px) {
		.as-frame {
			padding: 0;
		}

		.as-sheet {
			border: 0;
			border-radius: 0;
		}

		.as-body {
			align-items: flex-start;
			padding-block: 20px 32px;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] {
			gap: 12px;
			padding-inline: 16px;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] .as-main-home {
			display: none;
		}

		.as-frame[data-layout='steps'] .as-mobile-back {
			display: inline-flex;
		}

		.as-frame[data-layout='steps'] .as-edge-track {
			display: none;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] .as-top {
			flex: 1;
			margin-inline-start: 0;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] .as-progress {
			flex: 1;
			padding-inline-end: 0;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] .as-track {
			display: block;
			flex: 1;
		}

		.as-frame[data-layout='steps'] .as-corner[data-has-progress='true'] .as-step {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}

		.as-frame[data-layout='steps'] .as-bar-back {
			display: none;
		}
	}

	@container auth (max-width: 639px) {
		.as-stage-top {
			padding-inline: 16px 8px;
		}

		.as-stage-main {
			align-items: flex-start;
			padding-top: 20px;
		}

		.as-crew-strip {
			gap: 5px;
		}

		.as-crew-pill {
			padding: 4px 8px 4px 6px;
			font-size: 11.5px;
		}

		.as-actions {
			flex: 1;
		}

		.as-actions > :global(*) {
			flex: 1 1 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.as-fill {
			transition: none;
		}
	}

	@container auth (min-width: 1024px) {
		.as-frame[data-layout='steps'] .as-preview-sheet {
			position: sticky;
			top: var(--nv-shell-inset);
			display: flex;
			height: calc(100svh - 2 * var(--nv-shell-inset));
			align-self: flex-start;
		}

		.as-frame[data-layout='steps'] .as-bar {
			padding-block: 16px 28px;
			border-top: 0;
		}
	}
</style>
