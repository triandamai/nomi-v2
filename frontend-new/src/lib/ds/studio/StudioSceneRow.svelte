<script lang="ts">
	import { m } from '$lib/paraglide/messages';

	// Design System / Sora Studio → Deck & video → Studio / Scene Row (oPftm) and Current (RKx5g): a
	// scene in Video Maker Studio's list. 8/10 in, 10 apart, 6 corners: when it starts in mono (text-3),
	// its name (ui, text; 500 on the current one) filling the row, its length in mono (text-3). The
	// current row sits on surface-2.
	type Props = { number: number; at: string; name: string; length: string; current?: boolean; onpick: () => void };
	let { number, at, name, length, current = false, onpick }: Props = $props();
</script>

<button
	type="button"
	aria-current={current ? 'true' : undefined}
	aria-label={m.studio_scene_label({ number: String(number), name, at, length })}
	onclick={onpick}
	class={['flex w-full cursor-pointer items-center gap-2.5 rounded-sm px-2.5 py-2 text-left outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus', current ? 'bg-surface-2' : 'hover:bg-surface']}
>
	<span class="shrink-0 font-mono text-label text-text-3">{at}</span>
	<span class={['min-w-0 flex-1 truncate text-ui text-text', current && 'font-medium']}>{name}</span>
	<span class="shrink-0 font-mono text-label text-text-3">{length}</span>
</button>
