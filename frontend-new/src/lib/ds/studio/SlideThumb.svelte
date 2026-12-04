<script lang="ts">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';

	// Design System / Sora Studio → Deck & video → Studio / Slide Thumb (I3Q2e) and Current (whfVe): a
	// slide in the Studio's list. 6/8 in, 8 apart: its number in mono (14 wide, right-aligned; text-3,
	// or text on the current one), then the slide itself at 112 × 63 (4 corners, a 1px border inside,
	// or 2px text on the current one). The current row sits on surface-2.
	type Props = { number: number; title: string; current?: boolean; onpick: () => void; slide: Snippet };
	let { number, title, current = false, onpick, slide }: Props = $props();
</script>

<button
	type="button"
	aria-current={current ? 'true' : undefined}
	aria-label={m.studio_slide_label({ number: String(number), title: title || m.studio_slide_untitled() })}
	onclick={onpick}
	class={['flex cursor-pointer items-center gap-2 rounded-sm px-2 py-1.5 outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus', current ? 'bg-surface-2' : 'hover:bg-surface']}
>
	<span class={['w-3.5 shrink-0 text-right font-mono text-label', current ? 'text-text' : 'text-text-3']}>{number}</span>
	<span data-part="slide" class={['pointer-events-none relative h-15.75 w-28 shrink-0 overflow-hidden rounded-xs outline', current ? '-outline-offset-2 outline-2 outline-text' : '-outline-offset-1 outline-border']}>{@render slide()}</span>
</button>
