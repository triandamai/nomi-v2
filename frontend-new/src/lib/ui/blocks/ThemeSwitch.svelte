<script lang="ts">
	import { Monitor, Moon, Sun } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { Theme } from '$lib/theme';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';

	type Props = { theme: Theme; onTheme: (theme: Theme) => void };

	let { theme, onTheme }: Props = $props();

	const options = [
		{ value: 'system', label: m.theme_system(), icon: Monitor, iconOnly: true },
		{ value: 'light', label: m.theme_light(), icon: Sun, iconOnly: true },
		{ value: 'dark', label: m.theme_dark(), icon: Moon, iconOnly: true },
	];
</script>

<Segmented ariaLabel={m.account_theme()} size="sm" class="theme-switch" {options} value={theme} onchange={(picked) => onTheme(picked as Theme)} />

<style>
	@media (pointer: coarse) {
		:global(.nv-seg.theme-switch[data-size][data-flow] .nv-seg-opt[data-icon-only='true']) {
			width: 40px;
			height: 34px;
		}
	}
</style>
