<script lang="ts" module>
	export type ChatProjectType = 'web' | 'presentation' | 'video';
</script>

<script lang="ts">
	import { ArrowRight, Clapperboard, Code, LoaderCircle, Presentation } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import Button from '../actions/Button.svelte';

	// Chat responses → Projects made in chat: Chat / Project Card (lEOBB), Opening (l7eHug), Web app
	// (D2ssTQ) and Video (C8Mec). A project the crew started from the chat: a 36 tile in the tint of
	// who makes it (Koda's for a web app, Sora's for a presentation or a video) with its kind's icon,
	// the name and a mono line on what it is and where it's at, then Open project (inverse, the main
	// action inside a card) under a divider. Just made, it counts down to opening by itself, with
	// Stay here to keep the person in the chat.
	type Props = {
		name: string;
		type: ChatProjectType;
		/** "web app · Rena is planning it". */
		line: string;
		href: string;
		/** The countdown while it's about to open by itself. */
		opening?: { seconds: number; onstay: () => void };
	};
	let { name, type, line, href, opening }: Props = $props();
	const ICON = { web: Code, presentation: Presentation, video: Clapperboard } as const;
</script>

<article class="flex w-full flex-col overflow-hidden rounded-md bg-surface outline -outline-offset-1 outline-border-strong" aria-label={name}>
	<div class="flex items-center gap-3 px-3.5 py-3">
		<span data-part="tile" class={['flex size-9 shrink-0 items-center justify-center rounded-sm', type === 'web' ? 'bg-crew-koda-bg text-crew-koda-ink' : 'bg-crew-sora-bg text-crew-sora-ink']}>
			<Icon icon={ICON[type]} size={18} />
		</span>
		<span class="flex min-w-0 flex-1 flex-col gap-0.5">
			<span class="truncate text-ui font-medium text-text">{name}</span>
			<span class="truncate font-mono text-label text-text-3">{line}</span>
		</span>
	</div>
	<div class="flex items-center gap-2 border-t border-border px-3.5 pt-1.75 pb-2">
		<Button variant="inverse" label={m.project_card_open()} iconEnd={ArrowRight} {href} />
		<span class="flex-1"></span>
		{#if opening}
			<span role="status" class="flex items-center gap-1.5 font-mono text-label text-text-2">
				<span class="inline-flex animate-spin motion-reduce:animate-none"><Icon icon={LoaderCircle} size={14} /></span>{m.project_card_opening({ seconds: String(opening.seconds) })}
			</span>
			<Button variant="ghost" label={m.project_card_stay()} onclick={opening.onstay} />
		{/if}
	</div>
</article>
