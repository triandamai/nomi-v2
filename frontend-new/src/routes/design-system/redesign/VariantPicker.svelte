<script lang="ts">
	import type { ScreenId, ThemeMode, VariantId } from './data';

	type Props = {
		variant: VariantId;
		screen: ScreenId;
		theme: ThemeMode;
		streaming: boolean;
		hidden: boolean;
		onvariant: (v: VariantId) => void;
		onscreen: (s: ScreenId) => void;
		ontheme: (t: ThemeMode) => void;
		ontogglestream: () => void;
		ontogglehide: () => void;
	};
	let { variant, screen, theme, streaming, hidden, onvariant, onscreen, ontheme, ontogglestream, ontogglehide }: Props = $props();

	const VARIANTS: { id: VariantId; label: string; hint: string }[] = [
		{ id: 'harness', label: 'Harness', hint: 'Dual-rail control plane' },
		{ id: 'studio', label: 'Studio', hint: 'Editorial & build canvas' },
		{ id: 'crew', label: 'Crew', hint: 'Channels & floating dock' },
	];

	const SCREENS: { id: ScreenId; label: string }[] = [
		{ id: 'home', label: 'Home' },
		{ id: 'chat', label: 'Chat' },
		{ id: 'build', label: 'Build chat' },
	];
</script>

{#if !hidden}
	<nav class="variant-picker" aria-label="Redesign explorer">
		<div class="variant-picker-group" role="group" aria-labelledby="vp-dir">
			<span class="variant-picker-heading" id="vp-dir">
				<svg aria-hidden="true" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v4a3 3 0 0 0 3 3h7" /><path d="m10 7 3 3-3 3" /></svg>
				Structure
			</span>
			{#each VARIANTS as item (item.id)}
				<button type="button" aria-pressed={variant === item.id} onclick={() => onvariant(item.id)}>
					<span class="vp-label">{item.label}</span>
					<span class="vp-hint">{item.hint}</span>
				</button>
			{/each}
		</div>

		<div class="variant-picker-group" role="group" aria-labelledby="vp-screen">
			<span class="variant-picker-heading" id="vp-screen">
				<svg aria-hidden="true" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v4a3 3 0 0 0 3 3h7" /><path d="m10 7 3 3-3 3" /></svg>
				Screen
			</span>
			{#each SCREENS as item (item.id)}
				<button type="button" aria-pressed={screen === item.id} onclick={() => onscreen(item.id)}>{item.label}</button>
			{/each}
		</div>

		<div class="variant-picker-group" role="group" aria-labelledby="vp-view">
			<span class="variant-picker-heading" id="vp-view">
				<svg aria-hidden="true" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v4a3 3 0 0 0 3 3h7" /><path d="m10 7 3 3-3 3" /></svg>
				Appearance
			</span>
			<div class="vp-row">
				<button type="button" aria-pressed={theme === 'dark'} onclick={() => ontheme('dark')}>Dark</button>
				<button type="button" aria-pressed={theme === 'light'} onclick={() => ontheme('light')}>Light</button>
			</div>
			<button type="button" aria-pressed={streaming} onclick={ontogglestream}>
				{streaming ? 'Streaming: On' : 'Streaming: Off'}
			</button>
		</div>

		<button type="button" class="vp-hide" onclick={ontogglehide}>Hide picker (H)</button>
	</nav>
{:else}
	<button type="button" class="vp-restore" onclick={ontogglehide} aria-label="Show redesign picker">
		{variant} · {screen} · H
	</button>
{/if}

<style>
	.variant-picker {
		position: fixed;
		right: 16px;
		bottom: 16px;
		z-index: 60;
		display: flex;
		flex-direction: column;
		gap: 12px;
		width: 212px;
		max-height: calc(100dvh - 32px);
		overflow-y: auto;
		scrollbar-width: none;
		padding: 8px;
		border-radius: 14px;
		background: rgb(18 18 20 / 0.94);
		box-shadow:
			inset 0 0 0 1px rgb(255 255 255 / 0.12),
			0 16px 40px -8px rgb(0 0 0 / 0.55);
		backdrop-filter: blur(12px);
		font: 13px/1.2 system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
		color: rgb(255 255 255 / 0.88);
		user-select: none;
	}

	.variant-picker-group {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.variant-picker-heading {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 4px 8px 4px;
		font-size: 11px;
		font-weight: 500;
		color: rgb(255 255 255 / 0.48);
	}

	.variant-picker button {
		all: unset;
		box-sizing: border-box;
		display: flex;
		flex-direction: column;
		gap: 2px;
		width: 100%;
		padding: 7px 9px;
		border-radius: 8px;
		font: inherit;
		color: rgb(255 255 255 / 0.65);
		cursor: pointer;
		transition: color 150ms ease-out, background-color 150ms ease-out;
	}

	.variant-picker button:hover {
		background: rgb(255 255 255 / 0.06);
		color: rgb(255 255 255 / 0.92);
	}

	.variant-picker button[aria-pressed='true'] {
		background: rgb(255 255 255 / 0.15);
		color: rgb(255 255 255);
		font-weight: 500;
	}

	.variant-picker button:focus-visible,
	.vp-restore:focus-visible {
		outline: 2px solid rgb(255 255 255 / 0.8);
		outline-offset: 2px;
	}

	.vp-label {
		font-size: 13px;
	}

	.vp-hint {
		font-size: 11px;
		color: rgb(255 255 255 / 0.45);
	}

	.vp-row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
	}

	.vp-row button {
		align-items: center;
		text-align: center;
	}

	.vp-hide {
		border-top: 1px solid rgb(255 255 255 / 0.08);
		padding-top: 9px;
		font-size: 11px;
		color: rgb(255 255 255 / 0.48);
	}

	.vp-restore {
		all: unset;
		position: fixed;
		right: 14px;
		bottom: 14px;
		z-index: 60;
		padding: 7px 12px;
		border-radius: 999px;
		background: rgb(18 18 20 / 0.9);
		box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.14);
		color: rgb(255 255 255 / 0.8);
		font: 500 12px/1 system-ui, -apple-system, sans-serif;
		cursor: pointer;
	}
</style>
