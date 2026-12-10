<script lang="ts">
	import { ArrowRight, Check, Plus, Rocket } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import type { DsPageId } from './catalog';

	type Props = {
		onNavigate: (page: DsPageId) => void;
	};

	let { onNavigate }: Props = $props();

	const CREW_IDS: CrewId[] = ['nomi', 'koda', 'dana', 'sora', 'kala', 'rena'];
</script>

<div class="bento-grid">
	<button type="button" class="tile tile-input" aria-label="Open Input and Form primitives" onclick={() => onNavigate('inputs')}>
		<div class="mini-field">
			<span class="mini-label">Workspace name</span>
			<span class="mini-input">Warung Kopi Bu Siti</span>
		</div>
	</button>

	<button type="button" class="tile tile-btn" aria-label="Open Button primitive" onclick={() => onNavigate('buttons')}>
		<div class="mini-btn-row">
			<span class="mini-cta">
				<Icon icon={Rocket} size={13} />
				<span>Publish</span>
				<span class="mini-cta-n">2</span>
			</span>
			<span class="mini-sec">
				<span>Button</span>
				<Icon icon={ArrowRight} size={12} />
			</span>
		</div>
	</button>

	<div class="tile-stack stack-tr">
		<button type="button" class="tile tile-type" aria-label="Open Typography foundation" onclick={() => onNavigate('typography')}>
			<span class="mini-pill">Geist Sans · tabular-nums</span>
			<span class="type-sample">
				Ship fast · <mark class="type-mark">Rp 249.000</mark>
			</span>
		</button>

		<button type="button" class="tile tile-think" aria-label="Open Thinking Timeline block" onclick={() => onNavigate('thinking-timeline')}>
			<span class="think-pill">
				<span class="think-shimmer">Thinking · editing QrisBanner.svelte</span>
				<span class="think-sec">4s</span>
			</span>
		</button>
	</div>

	<button type="button" class="tile tile-rail" aria-label="Open Thinking Timeline steps" onclick={() => onNavigate('thinking-timeline')}>
		<span class="spine-dots" aria-hidden="true">
			<span class="s-dot"></span>
			<span class="s-dot"></span>
			<span class="s-dot s-active"></span>
			<span class="s-dot"></span>
			<span class="s-dot"></span>
			<span class="s-dot s-done"></span>
		</span>
	</button>

	<button type="button" class="tile tile-hero" aria-label="Open Nomi Aura foundation" onclick={() => onNavigate('aura')}>
		<span class="hero-aura" data-nv-aura-backdrop aria-hidden="true"></span>
		<span class="hero-halo" data-nv-aura-halo aria-hidden="true"></span>
		<Mascot agent="nomi" size={96} live mood="happy" />
		<h1 class="hero-title">Nomi<br />Design System</h1>
	</button>

	<div class="tile-stack stack-mr">
		<button type="button" class="tile" aria-label="Open Selection primitives" onclick={() => onNavigate('selection')}>
			<div class="mini-sel-row">
				<Badge tone="warn">Needs you · 1</Badge>
				<Badge tone="accent" dot>Live v3</Badge>
				<span class="mini-switch" aria-hidden="true"><span class="mini-thumb"></span></span>
			</div>
		</button>

		<button type="button" class="tile" aria-label="Open Mascots foundation" onclick={() => onNavigate('mascots')}>
			<div class="crew-row">
				{#each CREW_IDS as id (id)}
					<Mascot agent={id} size={32} live={false} />
				{/each}
			</div>
		</button>
	</div>

	<button type="button" class="tile tile-colors" aria-label="Open Colors foundation" onclick={() => onNavigate('colors')}>
		<div class="swatch-col" aria-hidden="true">
			<span class="sw-dot sw-1"></span>
			<span class="sw-dot sw-2"></span>
			<span class="sw-dot sw-3"></span>
			<span class="sw-dot sw-4"></span>
			<span class="sw-dot sw-5"></span>
		</div>
	</button>

	<button type="button" class="tile tile-model" aria-label="Open Model Picker block" onclick={() => onNavigate('model-picker')}>
		<div class="mini-menu">
			<div class="mm-row mm-on">
				<span>DeepSeek V4 Flash</span>
				<span class="mm-check"><Icon icon={Check} size={12} /></span>
			</div>
			<div class="mm-row">
				<span>Claude Sonnet 4.5</span>
				<span class="mm-tag">Best</span>
			</div>
			<div class="mm-seg">
				<span>Low</span>
				<span>Medium</span>
				<span class="mm-seg-on">High</span>
			</div>
		</div>
	</button>

	<button type="button" class="tile tile-plan" aria-label="Open Settings and Plan blocks" onclick={() => onNavigate('settings-plan')}>
		<div class="mini-plan">
			<div class="mp-top">
				<span>Starter plan</span>
				<span class="mp-plus"><Icon icon={Plus} size={12} /></span>
			</div>
			<div class="mp-track"><span class="mp-fill"></span></div>
			<div class="mp-bot">
				<span>62% credits used</span>
				<span>Resets 1 Oct</span>
			</div>
		</div>
	</button>
</div>

<style>
	.bento-grid {
		display: grid;
		height: 100%;
		min-height: 680px;
		width: 100%;
		grid-template-columns: 168px minmax(0, 1.35fr) minmax(0, 0.9fr) minmax(0, 1.15fr);
		grid-template-rows: 170px minmax(260px, 1fr) 196px;
		gap: 8px;
		padding: 8px;
		background: var(--nv-rail);
	}

	.tile {
		position: relative;
		isolation: isolate;
		display: flex;
		min-width: 0;
		align-items: center;
		justify-content: center;
		padding: 20px;
		overflow: hidden;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		transition: border-color 140ms ease, background 140ms ease;
	}

	@media (hover: hover) {
		.tile:hover {
			border-color: var(--nv-border-strong);
			background: color-mix(in oklab, var(--nv-surface) 55%, var(--nv-bg));
		}
	}

	.tile-stack {
		display: grid;
		grid-template-rows: 1fr 1fr;
		gap: 8px;
		min-height: 0;
	}

	.tile-input {
		grid-column: 1 / 3;
		grid-row: 1;
	}

	.tile-btn {
		grid-column: 3;
		grid-row: 1;
	}

	.stack-tr {
		grid-column: 4;
		grid-row: 1;
	}

	.tile-rail {
		grid-column: 1;
		grid-row: 2;
	}

	.tile-hero {
		grid-column: 2 / 4;
		grid-row: 2;
		flex-direction: column;
		gap: 12px;
		text-align: center;
	}

	.stack-mr {
		grid-column: 4;
		grid-row: 2;
	}

	.tile-colors {
		grid-column: 1;
		grid-row: 3;
	}

	.tile-model {
		grid-column: 2 / 3;
		grid-row: 3;
	}

	.tile-plan {
		grid-column: 3 / 5;
		grid-row: 3;
	}

	.mini-field {
		display: flex;
		width: 100%;
		max-width: 300px;
		flex-direction: column;
		gap: 7px;
	}

	.mini-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.mini-input {
		display: flex;
		height: 38px;
		align-items: center;
		padding-inline: 12px;
		border-radius: 9px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
	}

	.mini-btn-row {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.mini-cta {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 34px;
		padding: 0 13px;
		border-radius: 9px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
	}

	.mini-cta-n {
		padding: 0 5px;
		border-radius: 999px;
		background: oklch(0 0 0 / 0.18);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.mini-sec {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
	}

	.tile-type {
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
	}

	.mini-pill {
		padding: 2px 8px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		font-size: 10.5px;
	}

	.type-sample {
		font-size: 15px;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.type-mark {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.tile-think {
		padding: 12px 14px;
	}

	.think-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 7px 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12px;
	}

	.think-shimmer {
		font-weight: 500;
		background: linear-gradient(
			90deg,
			var(--nv-text-3) 0%,
			var(--nv-text-3) 36%,
			var(--nv-text) 50%,
			var(--nv-text-3) 64%,
			var(--nv-text-3) 100%
		);
		background-size: 240% 100%;
		background-clip: text;
		-webkit-background-clip: text;
		color: transparent;
		animation: ds-shimmer 2s linear infinite;
	}

	@keyframes ds-shimmer {
		0% {
			background-position: 120% 0;
		}
		100% {
			background-position: -120% 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.think-shimmer {
			animation: none;
			background: none;
			color: var(--nv-text-2);
		}
	}

	.think-sec {
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.spine-dots {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 16px;
	}

	.s-dot {
		width: 5px;
		height: 5px;
		border-radius: 999px;
		background: var(--nv-border-strong);
	}

	.s-active {
		width: 10px;
		height: 10px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 6px var(--nv-accent-soft);
	}

	.s-done {
		width: 7px;
		height: 7px;
		background: var(--nv-accent-text);
	}

	.hero-aura {
		position: absolute;
		inset: -20px;
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
		z-index: -2;
	}

	.hero-halo {
		position: absolute;
		width: 220px;
		height: 220px;
		opacity: 0.45;
		pointer-events: none;
		z-index: -1;
	}

	.hero-title {
		margin: 0;
		font-size: 36px;
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
	}

	.mini-sel-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 8px;
	}

	.mini-switch {
		display: inline-flex;
		align-items: center;
		justify-content: flex-end;
		width: 36px;
		height: 20px;
		padding: 2px;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.mini-thumb {
		width: 16px;
		height: 16px;
		border-radius: 999px;
		background: var(--nv-accent-ink);
	}

	.crew-row {
		display: grid;
		grid-template-columns: repeat(3, 32px);
		align-items: center;
		justify-content: center;
		gap: 12px 18px;
	}

	.swatch-col {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sw-dot {
		width: 16px;
		height: 16px;
		border-radius: 6px;
	}

	.sw-1 {
		background: var(--nv-accent);
	}

	.sw-2 {
		background: var(--nv-warn-badge-bg);
	}

	.sw-3 {
		background: var(--nv-info);
	}

	.sw-4 {
		background: var(--nv-violet);
	}

	.sw-5 {
		background: var(--nv-danger);
	}

	.mini-menu {
		display: flex;
		width: 100%;
		max-width: 240px;
		flex-direction: column;
		gap: 5px;
		padding: 10px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12px;
	}

	.mm-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 6px 8px;
		border-radius: 7px;
		color: var(--nv-text-2);
	}

	.mm-on {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	.mm-check {
		color: var(--nv-accent-text);
		display: inline-flex;
	}

	.mm-tag {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-bg);
		font-size: 10px;
		color: var(--nv-text-3);
	}

	.mm-seg {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 3px;
		margin-top: 4px;
		padding: 3px;
		border-radius: 8px;
		background: var(--nv-bg);
		text-align: center;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.mm-seg-on {
		border-radius: 5px;
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
		padding-block: 3px;
	}

	.mini-plan {
		display: flex;
		width: 100%;
		max-width: 300px;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mp-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 13px;
		font-weight: 600;
	}

	.mp-plus {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: 999px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.mp-track {
		height: 5px;
		width: 100%;
		border-radius: 999px;
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.mp-fill {
		display: block;
		width: 62%;
		height: 100%;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.mp-bot {
		display: flex;
		justify-content: space-between;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	@media (max-width: 1023px) {
		.bento-grid {
			height: auto;
			min-height: 0;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			grid-template-rows: auto;
		}

		.tile-input,
		.tile-btn,
		.stack-tr,
		.tile-rail,
		.tile-hero,
		.stack-mr,
		.tile-colors,
		.tile-model,
		.tile-plan {
			grid-column: auto;
			grid-row: auto;
		}

		.tile-hero {
			grid-column: 1 / -1;
			min-height: 240px;
		}

		.tile-rail,
		.tile-colors {
			min-height: 120px;
		}

		.spine-dots,
		.swatch-col {
			flex-direction: row;
		}
	}

	@media (max-width: 640px) {
		.bento-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.hero-title {
			font-size: 28px;
		}
	}
</style>
