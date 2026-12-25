<script lang="ts">
	import { ChevronDown, Hammer, ListChecks } from '@lucide/svelte';
	import type { BuildMode } from '$lib/adapters/build';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import ChoiceMenu from './ChoiceMenu.svelte';

	type Props = { value: BuildMode; align?: 'start' | 'end'; onchange: (mode: BuildMode) => void };
	let { value, align = 'start', onchange }: Props = $props();

	let root = $state<HTMLSpanElement>();
	let said = $state('');

	const apple = typeof navigator !== 'undefined' && /mac|iphone|ipad/i.test(navigator.userAgent);
	const keys = apple ? '⌥ P' : 'Alt P';

	function pick(mode: BuildMode) {
		if (mode === value) return;
		said = mode === 'plan' ? m.mode_now_plan() : m.mode_now_build();
		onchange(mode);
	}

	function typingElsewhere(target: EventTarget | null) {
		if (!(target instanceof HTMLElement) || !target.matches('input, textarea, select, [contenteditable]')) return false;
		return !root?.closest('[data-composer], [data-nv-composer]')?.contains(target);
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.code !== 'KeyP' || !event.altKey || event.metaKey || event.ctrlKey || event.shiftKey || typingElsewhere(event.target)) return;
		event.preventDefault();
		pick(value === 'plan' ? 'build' : 'plan');
	}
</script>

<svelte:window {onkeydown} />

<span bind:this={root} class="bmp-root" data-mode={value}>
	<ChoiceMenu
		ariaLabel={m.mode_aria()}
		{align}
		{value}
		choices={[
			{ value: 'build', title: m.mode_build(), detail: m.mode_build_detail(), keys: value === 'plan' ? keys : undefined },
			{ value: 'plan', title: m.mode_plan(), detail: m.mode_plan_detail(), keys: value === 'build' ? keys : undefined },
		]}
		onpick={pick}
	>
		{#snippet trigger()}
			<Icon icon={value === 'plan' ? ListChecks : Hammer} size={13} />
			<span>{value === 'plan' ? m.mode_plan() : m.mode_build()}</span>
			<Icon icon={ChevronDown} size={12} />
		{/snippet}
	</ChoiceMenu>
	<span class="sr-only" role="status">{said}</span>
</span>

<style>
	.bmp-root {
		display: inline-flex;
		flex-shrink: 0;
	}

	.bmp-root[data-mode='plan'] :global(.chm-trigger) {
		color: var(--nv-accent-text);
	}
</style>
