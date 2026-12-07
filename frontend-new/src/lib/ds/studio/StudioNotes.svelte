<script lang="ts">
	import { m } from '$lib/paraglide/messages';

	// Design System / Sora Studio → Deck & video → Studio / Notes (a1eVwP): the current slide's speaker
	// notes. Surface, 10 corners, a border inside, 10/14 in, 4 apart: SPEAKER NOTES (the mono label),
	// then the notes (caption, text-2, 1.45). A slide without notes says so. Video Maker Studio names
	// the scene in the label ("SCENE 3 · PRE-ORDER · 5S") and says a scene has none.
	type Props = {
		notes: string;
		/** The label over the notes; "Speaker notes" by default. */
		label?: string;
		/** What it says when there are none; "This slide has no notes." by default. */
		none?: string;
	};
	let { notes, label, none }: Props = $props();
</script>

<section aria-label={label ?? m.studio_notes()} class="flex w-full flex-col gap-1 rounded-md bg-surface px-3.5 py-2.5 outline -outline-offset-1 outline-border">
	<h2 class="font-mono text-label tracking-label text-text-3 uppercase">{label ?? m.studio_notes()}</h2>
	<p class={['text-caption leading-comfy', notes ? 'text-text-2' : 'text-text-3']}>{notes || (none ?? m.studio_notes_none())}</p>
</section>
