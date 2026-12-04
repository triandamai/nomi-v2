<script lang="ts">
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import IconButton from '../actions/IconButton.svelte';

	// Design System / Sora Studio → Deck & video → Studio / Slide Nav (hTkzP): the previous and next
	// slide (ghost icon buttons) around where the deck is ("3 / 12", mono, text-2), 6 apart.
	type Props = { index: number; count: number; onprev: () => void; onnext: () => void };
	let { index, count, onprev, onnext }: Props = $props();
</script>

<div class="flex items-center gap-1.5">
	<IconButton icon={ChevronLeft} label={m.studio_slide_previous()} variant="ghost" disabled={index <= 0} onclick={onprev} />
	<span class="font-mono text-label text-text-2">{index + 1} / {count}</span>
	<IconButton icon={ChevronRight} label={m.studio_slide_next()} variant="ghost" disabled={index >= count - 1} onclick={onnext} />
</div>
