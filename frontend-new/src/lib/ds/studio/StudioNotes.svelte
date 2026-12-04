<script lang="ts">
	import { m } from '$lib/paraglide/messages';

	// Design System / Sora Studio → Deck & video → Studio / Notes (a1eVwP): the current slide's speaker
	// notes. Surface, 10 corners, a border inside, 10/14 in, 4 apart: SPEAKER NOTES (the mono label),
	// then the notes (caption, text-2, 1.45). A slide without notes says so.
	type Props = { notes: string };
	let { notes }: Props = $props();
</script>

<section aria-label={m.studio_notes()} class="flex w-full flex-col gap-1 rounded-md bg-surface px-3.5 py-2.5 outline -outline-offset-1 outline-border">
	<h2 class="font-mono text-label tracking-label text-text-3 uppercase">{m.studio_notes()}</h2>
	<p class={['text-caption leading-comfy', notes ? 'text-text-2' : 'text-text-3']}>{notes || m.studio_notes_none()}</p>
</section>
