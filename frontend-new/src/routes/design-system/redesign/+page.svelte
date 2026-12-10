<script lang="ts">
	import { browser } from '$app/environment';
	import { page } from '$app/state';
	import HarnessDirection from './HarnessDirection.svelte';
	import StudioDirection from './StudioDirection.svelte';
	import CrewDirection from './CrewDirection.svelte';
	import VariantPicker from './VariantPicker.svelte';
	import type { ScreenId, ThemeMode, VariantId } from './data';

	const VARIANTS: VariantId[] = ['harness', 'studio', 'crew'];
	const SCREENS: ScreenId[] = ['home', 'chat', 'build'];

	function readVariant(): VariantId {
		const raw = page.url.searchParams.get('__variant');
		return VARIANTS.includes(raw as VariantId) ? (raw as VariantId) : 'harness';
	}

	function readScreen(): ScreenId {
		const raw = page.url.searchParams.get('__screen');
		return SCREENS.includes(raw as ScreenId) ? (raw as ScreenId) : 'home';
	}

	function readTheme(v: VariantId): ThemeMode {
		const raw = page.url.searchParams.get('__theme');
		if (raw === 'dark' || raw === 'light') return raw;
		return v === 'studio' ? 'light' : 'dark';
	}

	let variant = $state<VariantId>(readVariant());
	let screen = $state<ScreenId>(readScreen());
	let theme = $state<ThemeMode>(readTheme(readVariant()));
	let streaming = $state(page.url.searchParams.get('__busy') === '1');
	let pickerHidden = $state(false);
	const pickerSuppressed = $derived(page.url.searchParams.get('__picker') === '0');

	function syncUrl() {
		if (!browser) return;
		const url = new URL(window.location.href);
		url.searchParams.set('__variant', variant);
		url.searchParams.set('__screen', screen);
		url.searchParams.set('__theme', theme);
		if (streaming) url.searchParams.set('__busy', '1');
		else url.searchParams.delete('__busy');
		window.history.replaceState({}, '', url);
	}

	function pickVariant(next: VariantId) {
		variant = next;
		theme = next === 'studio' ? 'light' : 'dark';
		syncUrl();
	}

	function pickScreen(next: ScreenId) {
		screen = next;
		syncUrl();
	}

	function pickTheme(next: ThemeMode) {
		theme = next;
		syncUrl();
	}

	function toggleStreaming() {
		streaming = !streaming;
		syncUrl();
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.metaKey || event.ctrlKey || event.altKey || event.defaultPrevented) return;
		const target = event.target as HTMLElement | null;
		if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT' || target.isContentEditable)) return;

		if (event.key.toLowerCase() === 'h') {
			event.preventDefault();
			pickerHidden = !pickerHidden;
			return;
		}
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			event.preventDefault();
			const idx = (VARIANTS.indexOf(variant) + 1) % VARIANTS.length;
			pickVariant(VARIANTS[idx]);
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			event.preventDefault();
			const idx = (VARIANTS.indexOf(variant) - 1 + VARIANTS.length) % VARIANTS.length;
			pickVariant(VARIANTS[idx]);
		}
	}
</script>

<svelte:head>
	<title>Nomi Redesign — {variant} / {screen}</title>
</svelte:head>

<svelte:window {onkeydown} />

<div data-theme={theme} class="h-dvh w-full overflow-hidden bg-bg text-text">
	{#if variant === 'harness'}
		<HarnessDirection {screen} {streaming} onscreen={pickScreen} />
	{:else if variant === 'studio'}
		<StudioDirection {screen} {streaming} onscreen={pickScreen} />
	{:else}
		<CrewDirection {screen} {streaming} onscreen={pickScreen} />
	{/if}
</div>

{#if !pickerSuppressed}
	<VariantPicker
		{variant}
		{screen}
		{theme}
		{streaming}
		hidden={pickerHidden}
		onvariant={pickVariant}
		onscreen={pickScreen}
		ontheme={pickTheme}
		ontogglestream={toggleStreaming}
		ontogglehide={() => (pickerHidden = !pickerHidden)}
	/>
{/if}
